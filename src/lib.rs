pub mod adaptor;
mod app;
pub mod config;
pub mod console;
pub mod demo;
pub mod http;
pub mod kernel;
pub mod modul;
pub mod modules;
pub mod routes;
pub mod testing;

pub use app::{configure, create};

#[path = "../database/seeders/mod.rs"]
pub mod seeders;
