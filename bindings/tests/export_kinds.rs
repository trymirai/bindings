mirai_bindings::setup!(export_kinds);

#[mirai_bindings::export(Structure)]
#[derive(Clone)]
pub struct StoreOptions {
    pub path: String,
    #[mirai_bindings::export(default = 4096)]
    pub buffer_size: u32,
}

#[mirai_bindings::export(Error(Flat))]
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
}

#[mirai_bindings::export(Class)]
#[derive(Clone)]
pub struct Store {
    path: String,
}

#[mirai_bindings::export(Implementation)]
impl Store {
    #[mirai_bindings::export(Method(Constructor))]
    pub fn new(path: String) -> Self {
        Self {
            path,
        }
    }

    #[mirai_bindings::export(Method)]
    pub fn read(&self) -> Result<String, StoreError> {
        Ok(std::fs::read_to_string(&self.path)?)
    }
}

#[mirai_bindings::export(Class)]
#[derive(Clone)]
pub struct Watcher {
    notify: std::sync::Arc<dyn Fn(String) + Send + Sync>,
}

#[mirai_bindings::export(Implementation)]
impl Watcher {
    #[mirai_bindings::export(Method(FactoryWithCallback))]
    pub fn create(callback: Box<dyn Fn(String) + Send + Sync>) -> Self {
        Self {
            notify: std::sync::Arc::from(callback),
        }
    }

    #[mirai_bindings::export(Method)]
    pub fn emit(
        &self,
        event: String,
    ) {
        (self.notify)(event);
    }
}
