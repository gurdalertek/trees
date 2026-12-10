use anyhow::{Context,Result};
use serde::{Serialize,Deserialize};
use std::{collections::BTreeSet,path::{Path,PathBuf}};
#[derive(Default,Serialize,Deserialize)]
#[serde(default)]
pub struct Preferences { pub favorites:BTreeSet<String>,pub directory:Option<PathBuf>,pub calendar_zone: u8 }
impl Preferences {
 pub fn path()->PathBuf {dirs::config_dir().unwrap_or_else(||PathBuf::from(".")).join("plant-explorer/preferences.json")}
 pub fn load()->Self {std::fs::read(Self::path()).ok().and_then(|b|serde_json::from_slice(&b).ok()).unwrap_or_default()}
 pub fn save(&self)->Result<()> {let p=Self::path();std::fs::create_dir_all(p.parent().context("Config parent")?)?;let tmp=p.with_extension("json.tmp");std::fs::write(&tmp,serde_json::to_vec_pretty(self)?)?;std::fs::rename(tmp,p)?;Ok(())}
}
pub fn default_data()->PathBuf { if let Some(p)=std::env::var_os("PLANT_EXPLORER_DATA"){return PathBuf::from(p);}let home=dirs::home_dir().unwrap_or_else(||PathBuf::from("."));home.join("PlantExplorer/data") }
pub fn usable(path:&Path)->bool {path.join("varieties.csv").is_file()||path.join("data/varieties.csv").is_file()}
