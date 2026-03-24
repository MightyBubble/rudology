use anyhow::Result;
use serde::{Deserialize, Serialize};
use wasmtime::{Config, Engine, component::Linker};

pub const MOD_WORLD_WIT: &str = include_str!("../../../wit/rudology-mod.wit");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModRuntime {
    DataOnly,
    WasmComponent,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModManifest {
    pub id: String,
    pub runtime: ModRuntime,
    pub entry: String,
}

#[derive(Debug, Default)]
pub struct ModHostState {
    pub emitted_commands: Vec<String>,
}

pub fn create_engine() -> Result<Engine> {
    let mut config = Config::new();
    config.wasm_component_model(true);
    Ok(Engine::new(&config)?)
}

pub fn create_linker(engine: &Engine) -> Linker<ModHostState> {
    Linker::new(engine)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wasmtime_engine_supports_component_model() {
        let engine = create_engine().unwrap();
        let _linker = create_linker(&engine);
        assert!(MOD_WORLD_WIT.contains("world rudology-mod"));
    }
}
