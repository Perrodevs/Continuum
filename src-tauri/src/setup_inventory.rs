mod artifact;

use crate::{
    intelligence::{models, resources},
    provider::{ProviderKind, ProviderManager},
    voice::whisper,
};
use serde::Serialize;
use std::path::Path;

pub use artifact::{Manager, Progress};

const GIB: u64 = 1024 * 1024 * 1024;
const STARTER_CONTEXT: usize = 4096;

#[derive(Serialize)]
pub struct Inventory {
    providers: Vec<Provider>,
    hardware: Hardware,
    dependencies: Vec<Dependency>,
}

#[derive(Serialize)]
struct Provider {
    id: ProviderKind,
    installed: Option<bool>,
    server: &'static str,
    model_list_complete: bool,
    loaded_list_complete: bool,
    management_url: &'static str,
    models: Vec<Model>,
}

#[derive(Serialize)]
struct Model {
    #[serde(flatten)]
    model: models::Model,
    recommendation: &'static str,
    explanation: &'static str,
    estimated_bytes: Option<u64>,
    recommended_context: Option<usize>,
}

#[derive(Serialize)]
struct Hardware {
    architecture: &'static str,
    logical_cpus: Option<usize>,
    apple_silicon: bool,
    macos_major: Option<u32>,
    #[serde(flatten)]
    resources: resources::Sample,
}

#[derive(Serialize)]
struct Dependency {
    id: &'static str,
    name: &'static str,
    status: &'static str,
    detail: &'static str,
    optional: bool,
    source: Option<&'static str>,
    license: Option<&'static str>,
    size_bytes: Option<u64>,
    sha256: Option<&'static str>,
}

impl Dependency {
    fn new(
        id: &'static str,
        name: &'static str,
        status: &'static str,
        detail: &'static str,
        optional: bool,
    ) -> Self {
        Self {
            id,
            name,
            status,
            detail,
            optional,
            source: None,
            license: None,
            size_bytes: None,
            sha256: None,
        }
    }
}

pub async fn inventory(manager: &ProviderManager, data: &Path) -> Inventory {
    let (studio, ollama) = tokio::join!(
        manager.setup_catalog(ProviderKind::LmStudio),
        manager.setup_catalog(ProviderKind::Ollama),
    );
    let resources = resources::sample();
    let hardware = Hardware {
        architecture: std::env::consts::ARCH,
        logical_cpus: std::thread::available_parallelism().ok().map(usize::from),
        apple_silicon: cfg!(all(target_os = "macos", target_arch = "aarch64")),
        macos_major: macos_major(),
        resources,
    };
    let voice_supported = cfg!(target_os = "macos");
    let (voice_state, voice_detail) = if voice_supported {
        artifact::status(data).await
    } else {
        (
            "unsupported",
            "Offline recognition currently requires the macOS Voice Engine.",
        )
    };
    let mut weights = Dependency::new(
        "whisper_base",
        "Whisper Base",
        voice_state,
        voice_detail,
        true,
    );
    weights.source = Some(artifact::SOURCE);
    weights.license = Some("MIT");
    weights.size_bytes = Some(whisper::SIZE);
    weights.sha256 = Some(whisper::SHA256);
    let mut voice_runtime = Dependency::new(
        "whisper_runtime",
        "whisper.cpp",
        if !voice_supported {
            "unsupported"
        } else if whisper::executable().is_some() {
            "installed"
        } else {
            "missing"
        },
        "Offline speech recognition uses the supported local whisper.cpp executable.",
        true,
    );
    voice_runtime.source = Some("https://github.com/ggml-org/whisper.cpp");
    voice_runtime.license = Some("MIT");
    let embedding_state = if studio.embeddings_loaded {
        "installed"
    } else if studio.embeddings_installed {
        if studio.loaded_list_complete {
            "unloaded"
        } else {
            "unknown"
        }
    } else if studio.model_list_complete {
        "missing"
    } else {
        "unknown"
    };
    let chat_state = if !studio.models.is_empty() || !ollama.models.is_empty() {
        "installed"
    } else if studio.model_list_complete && ollama.model_list_complete {
        "missing"
    } else {
        "unknown"
    };
    let dependencies = vec![
        Dependency::new("chat_model", "Local chat model", chat_state,
            "LM Studio or Ollama manages the model files. Chat needs a compatible model. You can finish setup before choosing one.", false),
        Dependency::new("embeddings", "Semantic search model", embedding_state,
            "Semantic memory search uses an optional LM Studio embedding model. Standard local memory works without it.", true),
        weights,
        voice_runtime,
        Dependency::new("sandbox", "Offline developer runtime", "unknown",
            "Agent commands require the separately verified offline runtime. See System Health for its current state.", true),
    ];
    let providers = [
        (
            ProviderKind::LmStudio,
            studio,
            "https://lmstudio.ai/docs/app/basics/download-model",
        ),
        (ProviderKind::Ollama, ollama, "https://ollama.com/library"),
    ]
    .into_iter()
    .map(|(id, catalog, management_url)| Provider {
        id,
        installed: local_installation(id),
        server: if catalog.reachable {
            "reachable"
        } else {
            "unreachable"
        },
        model_list_complete: catalog.model_list_complete,
        loaded_list_complete: catalog.loaded_list_complete,
        management_url,
        models: catalog
            .models
            .into_iter()
            .map(|entry| recommend(entry, &hardware.resources))
            .collect(),
    })
    .collect();
    Inventory {
        providers,
        hardware,
        dependencies,
    }
}

#[cfg(target_os = "macos")]
fn macos_major() -> Option<u32> {
    let mut version = [0u8; 32];
    let mut size = version.len();
    // sysctlbyname writes at most the supplied buffer length and returns its actual size.
    let status = unsafe {
        libc::sysctlbyname(
            c"kern.osproductversion".as_ptr(),
            version.as_mut_ptr().cast(),
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    if status != 0 {
        return None;
    }
    std::ffi::CStr::from_bytes_with_nul(version.get(..size)?)
        .ok()?
        .to_str()
        .ok()?
        .split('.')
        .next()?
        .parse()
        .ok()
}

#[cfg(not(target_os = "macos"))]
fn macos_major() -> Option<u32> {
    None
}

fn local_installation(provider: ProviderKind) -> Option<bool> {
    let (system, home) = match provider {
        ProviderKind::LmStudio => (
            &["/Applications/LM Studio.app/Contents/MacOS/LM Studio"][..],
            &[
                "Applications/LM Studio.app/Contents/MacOS/LM Studio",
                ".lmstudio/bin/lms",
            ][..],
        ),
        ProviderKind::Ollama => (
            &[
                "/Applications/Ollama.app/Contents/MacOS/Ollama",
                "/opt/homebrew/bin/ollama",
                "/usr/local/bin/ollama",
                "/usr/bin/ollama",
            ][..],
            &["Applications/Ollama.app/Contents/MacOS/Ollama"][..],
        ),
        _ => return None,
    };
    let is_file = |path: &Path| {
        path.metadata().is_ok_and(|metadata| {
            if !metadata.is_file() {
                return false;
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                metadata.permissions().mode() & 0o111 != 0
            }
            #[cfg(not(unix))]
            true
        })
    };
    (system.iter().any(|path| is_file(Path::new(path)))
        || std::env::var_os("HOME")
            .map(std::path::PathBuf::from)
            .filter(|dir| dir.is_absolute())
            .is_some_and(|dir| home.iter().any(|path| is_file(&dir.join(path)))))
    .then_some(true)
}

fn recommend(model: models::Model, host: &resources::Sample) -> Model {
    // The size estimate accounts for model format and quantization through
    // observed weights. Context-cache geometry and runtime overhead can vary.
    let estimated_bytes = model.loaded_bytes.or_else(|| {
        model
            .model_bytes
            .map(|bytes| bytes.saturating_mul(135) / 100 + GIB / 2)
    });
    let context_cap = model
        .loaded_context
        .into_iter()
        .chain(model.advertised_context)
        .min();
    let recommended_context = context_cap
        .filter(|cap| *cap >= 1024)
        .map(|cap| cap.min(STARTER_CONTEXT));
    let (recommendation, explanation) = match (host.pressure, host.physical_bytes, estimated_bytes, context_cap) {
        (resources::Pressure::Warning | resources::Pressure::Critical, _, _, _) =>
            ("not_recommended", "The system reports high memory pressure. Wait for it to ease before starting model work."),
        (_, _, _, Some(cap)) if cap < 1024 =>
            ("not_recommended", "The provider only reports a context below Continuum’s minimum."),
        (_, Some(total), Some(estimated), _) if total > 0 && estimated > total / 4 * 3 =>
            ("not_recommended", "The starting estimate exceeds three quarters of installed memory."),
        (resources::Pressure::Normal, Some(total), Some(estimated), Some(_)) if total > 0 && estimated <= total / 20 * 11 =>
            ("comfortable", "The starting estimate is under 55% of installed memory at normal pressure. Other workloads can affect the fit."),
        (_, Some(total), Some(_), _) if total > 0 =>
            ("constrained", "The estimate leaves limited headroom, or context and system pressure information is incomplete. Start small."),
        _ => ("unknown", "The provider or operating system did not report enough information to estimate the fit."),
    };
    Model {
        model,
        recommendation,
        explanation,
        estimated_bytes,
        recommended_context,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "macos")]
    #[test]
    fn inventory_reads_the_product_major_version_not_the_darwin_version() {
        let product = std::process::Command::new("/usr/bin/sw_vers")
            .arg("-productVersion")
            .output()
            .unwrap();
        assert!(product.status.success());
        let reported = String::from_utf8(product.stdout).unwrap();
        let expected: u32 = reported.trim().split('.').next().unwrap().parse().unwrap();
        assert_eq!(macos_major(), Some(expected));
    }

    fn host(pressure: resources::Pressure) -> resources::Sample {
        resources::Sample {
            physical_bytes: Some(24 * GIB),
            swap_used_bytes: Some(0),
            pressure,
            inference_limit: 1,
        }
    }

    fn model(bytes: u64, context: Option<usize>) -> models::Model {
        models::Model {
            id: "synthetic".into(),
            provider: ProviderKind::LmStudio,
            loaded: false,
            runtime_id: None,
            advertised_context: context,
            loaded_context: None,
            model_bytes: Some(bytes),
            loaded_bytes: None,
            format: Some("gguf".into()),
            quantization: Some("Q4_K_M".into()),
            architecture: None,
            tools_advertised: None,
            accepted_contracts: 0,
            last_inference_ms: None,
        }
    }

    #[test]
    fn recommendation_respects_pressure_reported_context_and_weight_size() {
        let normal = host(resources::Pressure::Normal);
        let small = recommend(model(4 * GIB, Some(2048)), &normal);
        assert_eq!(small.recommendation, "comfortable");
        assert_eq!(small.recommended_context, Some(2048));
        assert_eq!(
            recommend(model(11 * GIB, Some(4096)), &normal).recommendation,
            "constrained"
        );
        assert_eq!(
            recommend(model(18 * GIB, Some(4096)), &normal).recommendation,
            "not_recommended"
        );
        assert_eq!(
            recommend(model(4 * GIB, None), &normal).recommendation,
            "constrained"
        );
        assert_eq!(
            recommend(
                model(4 * GIB, Some(4096)),
                &host(resources::Pressure::Warning)
            )
            .recommendation,
            "not_recommended"
        );
        assert_eq!(
            recommend(model(4 * GIB, Some(512)), &normal).recommended_context,
            None
        );
    }
}
