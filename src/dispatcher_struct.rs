use std::future::Future;
use std::pin::Pin;

pub type AppFuture = Pin<Box<dyn Future<Output = ()> + Send>>;
pub type AppCallback = fn(Vec<String>) -> AppFuture;

#[derive(Clone, Copy)]
pub struct AppEntry {
    pub long_id: &'static str,
    pub short_id: &'static str,
    pub desc: &'static str,
    pub func_ptr: AppCallback,
}

