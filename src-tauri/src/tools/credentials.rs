use crate::db::Result;
use zeroize::Zeroizing;

#[cfg(target_os = "macos")]
use security_framework::passwords::{
    delete_generic_password_options, generic_password, set_generic_password_options,
    PasswordOptions,
};

pub struct Keychain {
    service: String,
}

impl Keychain {
    pub fn new(service: impl Into<String>) -> Self {
        Self {
            service: service.into(),
        }
    }

    pub fn write(&self, id: &str, value: &[u8]) -> Result<()> {
        #[cfg(target_os = "macos")]
        return set_generic_password_options(
            value,
            PasswordOptions::new_generic_password(&self.service, id),
        )
        .map_err(|_| "Could not save the integration credential in macOS Keychain.".into());
        #[cfg(not(target_os = "macos"))]
        Err("Secure integration credentials require macOS.".into())
    }

    pub fn read(&self, id: &str) -> Result<Zeroizing<Vec<u8>>> {
        #[cfg(target_os = "macos")]
        return generic_password(PasswordOptions::new_generic_password(&self.service, id))
            .map(Zeroizing::new)
            .map_err(|_| {
                "Integration credential is missing or inaccessible in macOS Keychain.".into()
            });
        #[cfg(not(target_os = "macos"))]
        Err("Secure integration credentials require macOS.".into())
    }

    pub fn delete(&self, id: &str) -> Result<()> {
        #[cfg(target_os = "macos")]
        return match delete_generic_password_options(PasswordOptions::new_generic_password(
            &self.service,
            id,
        )) {
            Ok(()) => Ok(()),
            Err(error) if error.code() == -25300 => Ok(()),
            Err(_) => Err("Could not revoke the integration credential in macOS Keychain.".into()),
        };
        #[cfg(not(target_os = "macos"))]
        Err("Secure integration credentials require macOS.".into())
    }
}

pub fn prompt(resource: &str, endpoint: &str) -> Result<Zeroizing<String>> {
    prompt_secret("Connect GitHub", &format!(
        "Repository {resource} at {endpoint}. Enter a fine-grained GitHub token with only Contents: Read. This native dialog stores the token in Keychain."
    ))
}

#[cfg(target_os = "macos")]
pub fn prompt_secret(title: &str, description: &str) -> Result<Zeroizing<String>> {
    use objc2::{MainThreadMarker, MainThreadOnly};
    use objc2_app_kit::{NSAlert, NSAlertFirstButtonReturn, NSSecureTextField};
    use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
    let main = MainThreadMarker::new().ok_or("Credential dialog must run on the main thread.")?;
    let alert = NSAlert::new(main);
    alert.setMessageText(&NSString::from_str(title));
    alert.setInformativeText(&NSString::from_str(description));
    let field = NSSecureTextField::initWithFrame(
        NSSecureTextField::alloc(main),
        NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(340.0, 26.0)),
    );
    alert.setAccessoryView(Some(&field));
    alert.addButtonWithTitle(&NSString::from_str("Save in Keychain"));
    alert.addButtonWithTitle(&NSString::from_str("Cancel"));
    if alert.runModal() != NSAlertFirstButtonReturn {
        return Err("Credential setup was cancelled.".into());
    }
    let value = Zeroizing::new(field.stringValue().to_string());
    field.setStringValue(&NSString::from_str(""));
    Ok(value)
}

#[cfg(not(target_os = "macos"))]
pub fn prompt_secret(_title: &str, _description: &str) -> Result<Zeroizing<String>> {
    Err("Integration authorization requires macOS Keychain.".into())
}

#[cfg(all(test, target_os = "macos"))]
#[test]
#[ignore = "Requires permission to create and delete one uniquely named synthetic keychain item"]
fn disposable_keychain_round_trip() {
    let store = Keychain::new("dev.posho.continuum.validation051");
    let id = uuid::Uuid::new_v4().to_string();
    store.write(&id, b"synthetic-first").unwrap();
    let first = store.read(&id).unwrap();
    let replaced = store.write(&id, b"synthetic-second");
    let second = store.read(&id);
    store.delete(&id).unwrap();
    assert_eq!(&*first, b"synthetic-first");
    replaced.unwrap();
    assert_eq!(&*second.unwrap(), b"synthetic-second");
    assert!(store.read(&id).is_err());
}
