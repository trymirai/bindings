uniffi::setup_scaffolding!();

#[bindings::export(Structure)]
#[derive(Clone)]
pub struct StoreOptions {
    pub path: String,
    #[bindings::export(default = 4096)]
    pub buffer_size: u32,
}

#[bindings::export(Error(Flat))]
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
}

#[bindings::export(Class)]
#[derive(Clone)]
pub struct Store {
    path: String,
}

#[bindings::export(Implementation)]
impl Store {
    #[bindings::export(Method(Constructor))]
    pub fn new(path: String) -> Self {
        Self {
            path,
        }
    }

    #[bindings::export(Method)]
    pub fn read(&self) -> Result<String, StoreError> {
        Ok(std::fs::read_to_string(&self.path)?)
    }
}
