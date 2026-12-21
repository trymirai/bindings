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

#[bindings::export(Class)]
#[derive(Clone)]
pub struct Watcher {
    notify: std::sync::Arc<dyn Fn(String) + Send + Sync>,
}

#[bindings::export(Implementation)]
impl Watcher {
    #[bindings::export(Method(FactoryWithCallback))]
    pub fn create(callback: Box<dyn Fn(String) + Send + Sync>) -> Self {
        Self {
            notify: std::sync::Arc::from(callback),
        }
    }

    #[bindings::export(Method)]
    pub fn emit(
        &self,
        event: String,
    ) {
        (self.notify)(event);
    }
}
