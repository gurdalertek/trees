use anyhow::Result;
use clap::{Parser,Subcommand};
use plant_explorer::{data::Database,prefs};
use std::path::PathBuf;
#[derive(Parser)]
#[command(name="plantexplorer",version,about="Native offline plant variety reference explorer")]
struct Args { #[arg(long,global=true)] data:Option<PathBuf>, #[command(subcommand)] command:Option<Command> }
#[derive(Subcommand)] enum Command {CheckData, Search {query:String,#[arg(long)] trees:bool,#[arg(long,default_value_t=20)] limit:usize}, Export {output:PathBuf,#[arg(long)] trees:bool,#[arg(long)] raw:bool}}
fn main()->Result<()> {let args=Args::parse();let p=args.data.or_else(||prefs::Preferences::load().directory.filter(|p|prefs::usable(p))).unwrap_or_else(prefs::default_data); match args.command {
 None=>plant_explorer::gui::run(p).map_err(|e|anyhow::anyhow!(e.to_string())),
 Some(cmd)=>{let db=Database::load(&p)?;match cmd{Command::CheckData=>println!("{}",serde_json::to_string_pretty(&db.report)?),Command::Search{query,trees,limit}=>{let filters=plant_explorer::data::Filters{search:query,trees,..Default::default()};for i in (0..db.plants.len()).filter(|&i|filters.matches(&db,i,&Default::default())).take(limit){let p=&db.plants[i];println!("{}\t{}\t{}",p.name,p.scientific,p.category);}},Command::Export{output,trees,raw}=>{let f=plant_explorer::data::Filters{trees,..Default::default()};let rows:Vec<_>=(0..db.plants.len()).filter(|&i|f.matches(&db,i,&Default::default())).collect();db.export(&output,&rows,!raw)?;println!("Exported {} varieties",rows.len());}}Ok(())}
}}
