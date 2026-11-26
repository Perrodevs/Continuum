use crate::{db::Result, integrity::digest, provider::ModelConfig};
use std::{
    collections::HashMap,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    sync::{Arc, Mutex},
};
use tokenizers::Tokenizer;

const MAX_BYTES: u64 = 32 * 1024 * 1024;

pub struct Counter {
    encoder: Option<Tokenizer>,
    cache: Mutex<HashMap<[u8; 32], usize>>,
    degraded: AtomicBool,
}

impl Default for Counter {
    fn default() -> Self {
        Self::new(None)
    }
}

impl Counter {
    fn new(encoder: Option<Tokenizer>) -> Self {
        Self {
            encoder,
            cache: Mutex::new(HashMap::new()),
            degraded: AtomicBool::new(false),
        }
    }

    pub fn kind(&self) -> &'static str {
        if self.encoder.is_none() {
            "estimated"
        } else if self.degraded.load(Ordering::Relaxed) {
            "mixed"
        } else {
            "model_specific"
        }
    }

    pub fn count(&self, text: &str) -> usize {
        // Estimate role and wrapper cost separately. Local files describe the text tokenizer only.
        const ROLE_OVERHEAD: usize = 8;
        if text.is_empty() {
            return ROLE_OVERHEAD;
        }
        use sha2::{Digest, Sha256};
        let key: [u8; 32] = Sha256::digest(text.as_bytes()).into();
        if let Ok(cache) = self.cache.lock() {
            if let Some(value) = cache.get(&key) {
                return *value;
            }
        }
        let tokens = if let Some(encoder) = &self.encoder {
            match encoder.encode_fast(text, false) {
                Ok(result) if !result.is_empty() => result.len(),
                _ => {
                    self.degraded.store(true, Ordering::Relaxed);
                    fallback(text)
                }
            }
        } else {
            fallback(text)
        };
        let count = tokens + ROLE_OVERHEAD;
        if let Ok(mut cache) = self.cache.lock() {
            if cache.len() >= 16_384 {
                cache.clear();
            }
            cache.insert(key, count);
        }
        count
    }
}

fn fallback(text: &str) -> usize {
    let mut ascii_text: usize = 0;
    let mut weight = 0;
    for character in text.chars() {
        if character.is_ascii_alphanumeric() || character == ' ' {
            ascii_text += 1;
        } else {
            weight += character.len_utf8();
        }
    }
    ascii_text.div_ceil(2) + weight
}

pub struct Registry {
    root: Option<PathBuf>,
    selected: Mutex<Option<(String, Arc<Counter>)>>,
    fallback: Arc<Counter>,
}

impl Registry {
    pub fn new(root: Option<PathBuf>) -> Self {
        Self {
            root,
            selected: Mutex::new(None),
            fallback: Arc::new(Counter::default()),
        }
    }

    fn key(config: &ModelConfig) -> String {
        let endpoint = if config.provider.id() == "compatible" {
            config
                .endpoint
                .as_deref()
                .unwrap_or("http://127.0.0.1:1234/v1")
                .trim_end_matches('/')
        } else {
            ""
        };
        digest(format!(
            "{}\0{endpoint}\0{}",
            config.provider.id(),
            config.model
        ))
    }

    pub fn resolve(&self, config: &ModelConfig) -> Arc<Counter> {
        let Some(root) = &self.root else {
            return self.fallback.clone();
        };
        let Ok(mut selected) = self.selected.lock() else {
            return self.fallback.clone();
        };
        let key = Self::key(config);
        if let Some((_, counter)) = selected.as_ref().filter(|(cached, _)| *cached == key) {
            return counter.clone();
        }
        let counter = read(&root.join(format!("{key}.json")))
            .and_then(|bytes| build(&bytes))
            .map(|encoder| Arc::new(Counter::new(Some(encoder))))
            .unwrap_or_else(|_| self.fallback.clone());
        *selected = Some((key, counter.clone()));
        counter
    }

    pub fn checked(&self, config: &ModelConfig, vocabulary: Option<usize>) -> Arc<Counter> {
        let counter = self.resolve(config);
        if let Some((encoder, expected)) = counter.encoder.as_ref().zip(vocabulary) {
            if encoder.get_vocab_size(true) != expected {
                return self.fallback.clone();
            }
        }
        counter
    }

    pub fn import(
        &self,
        config: &ModelConfig,
        path: &Path,
        vocabulary: Option<usize>,
    ) -> Result<()> {
        crate::provider::validate_config(config)?;
        if config.model.trim().is_empty() {
            return Err("Select a model before importing its tokenizer.".into());
        }
        let root = self
            .root
            .as_ref()
            .ok_or("Tokenizer storage is unavailable.")?;
        let bytes = read(path)?;
        let encoder = build(&bytes)?;
        if vocabulary.is_some_and(|size| encoder.get_vocab_size(true) != size) {
            return Err("Tokenizer vocabulary does not match provider metadata.".into());
        }
        fs::create_dir_all(root).map_err(|_| "Cannot create tokenizer directory.")?;
        let key = Self::key(config);
        let mut selected = self
            .selected
            .lock()
            .map_err(|_| "Tokenizer cache unavailable.")?;
        let mut output =
            tempfile::NamedTempFile::new_in(root).map_err(|_| "Cannot prepare tokenizer cache.")?;
        output
            .write_all(&bytes)
            .map_err(|_| "Cannot save tokenizer.")?;
        output
            .as_file()
            .sync_all()
            .map_err(|_| "Cannot flush tokenizer.")?;
        output
            .persist(root.join(format!("{key}.json")))
            .map_err(|_| "Cannot publish tokenizer.")?;
        *selected = Some((key, Arc::new(Counter::new(Some(encoder)))));
        Ok(())
    }

    pub fn clear(&self, config: &ModelConfig) -> Result<()> {
        let root = self
            .root
            .as_ref()
            .ok_or("Tokenizer storage is unavailable.")?;
        let key = Self::key(config);
        let mut selected = self
            .selected
            .lock()
            .map_err(|_| "Tokenizer cache unavailable.")?;
        match fs::remove_file(root.join(format!("{key}.json"))) {
            Ok(()) => (),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => (),
            Err(_) => return Err("Cannot remove the bound tokenizer.".into()),
        }
        *selected = None;
        Ok(())
    }
}

fn read(path: &Path) -> Result<Vec<u8>> {
    if !fs::symlink_metadata(path).is_ok_and(|info| info.is_file() && info.len() <= MAX_BYTES) {
        return Err("Select a regular tokenizer.json file up to 32 MiB.".into());
    }
    let mut bytes = Vec::new();
    fs::File::open(path)
        .and_then(|file| file.take(MAX_BYTES + 1).read_to_end(&mut bytes))
        .map_err(|_| "Cannot read tokenizer.")?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err("Tokenizer file exceeds 32 MiB.".into());
    }
    Ok(bytes)
}

fn build(bytes: &[u8]) -> Result<Tokenizer> {
    let mut encoder =
        Tokenizer::from_bytes(bytes).map_err(|_| "Unsupported Hugging Face tokenizer.json.")?;
    encoder
        .with_truncation(None)
        .map_err(|_| "Cannot disable tokenizer truncation.")?;
    encoder.with_padding(None);
    Ok(encoder)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn binds_exact_model_identity_and_loads_offline_after_restart() {
        let dir = tempfile::tempdir().unwrap();
        let fixture = dir.path().join("tokenizer.json");
        let mut encoder = Tokenizer::new(
            tokenizers::models::wordlevel::WordLevel::builder()
                .files({
                    let vocab = dir.path().join("vocab.json");
                    fs::write(&vocab, br#"{"[UNK]":0,"hello":1,"world":2}"#).unwrap();
                    vocab.to_string_lossy().into_owned()
                })
                .unk_token("[UNK]".into())
                .build()
                .unwrap(),
        );
        encoder.with_pre_tokenizer(Some(tokenizers::pre_tokenizers::whitespace::Whitespace));
        encoder.save(&fixture, false).unwrap();
        let root = dir.path().join("cache");
        let registry = Registry::new(Some(root.clone()));
        let mut config = ModelConfig {
            model: "fixture-model".into(),
            ..Default::default()
        };
        assert_eq!(registry.resolve(&config).kind(), "estimated");
        assert!(registry.import(&config, &fixture, Some(16)).is_err());
        registry.import(&config, &fixture, Some(3)).unwrap();
        assert_eq!(registry.checked(&config, Some(16)).kind(), "estimated");
        assert_eq!(registry.resolve(&config).count("hello world"), 10);
        assert_eq!(
            Registry::new(Some(root)).resolve(&config).kind(),
            "model_specific"
        );
        config.model = "unrelated-model".into();
        assert_eq!(registry.resolve(&config).kind(), "estimated");
        assert!(Counter::default().count("🙂按") >= 15);
    }
}
