//! Lossless CSV import, indexed cultivar joins, conservative filters and descriptive analytics.
use anyhow::{ensure, Context, Result};
use serde::Serialize;
use std::{collections::{BTreeMap, BTreeSet, HashMap}, path::{Path, PathBuf}};

pub const FILES: [&str; 7] = ["varieties", "categories", "zones", "planting_calendar", "companion_plants", "nutrition", "sources"];
pub const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
pub const ACTIVITIES: [(&str, &str); 4] = [("Indoor sow", "indoor_sow"), ("Transplant", "outdoor_transplant"), ("Direct sow", "direct_sow"), ("Harvest", "harvest")];
pub const NUTRIENTS: [(&str, &str); 19] = [("Calories (kcal)","calories"),("Protein (g)","protein_g"),("Fat (g)","fat_g"),("Carbohydrates (g)","carbohydrates_g"),("Fiber (g)","fiber_g"),("Sugar (g)","sugar_g"),("Vitamin A (µg RAE)","vitamin_a_mcg_rae"),("Vitamin C (mg)","vitamin_c_mg"),("Vitamin E (mg)","vitamin_e_mg"),("Vitamin K (µg)","vitamin_k_mcg"),("Vitamin B6 (mg)","vitamin_b6_mg"),("Folate (µg)","folate_mcg"),("Calcium (mg)","calcium_mg"),("Iron (mg)","iron_mg"),("Magnesium (mg)","magnesium_mg"),("Phosphorus (mg)","phosphorus_mg"),("Potassium (mg)","potassium_mg"),("Zinc (mg)","zinc_mg"),("Selenium (µg)","selenium_mcg")];

#[derive(Debug, Clone)]
pub struct Table { pub headers: Vec<String>, pub rows: Vec<Vec<String>>, cols: HashMap<String,usize> }
impl Table {
    pub fn read(path: &Path, required: &[&str]) -> Result<Self> {
        let mut reader = csv::ReaderBuilder::new().from_path(path).with_context(|| format!("Opening {}", path.display()))?;
        let headers: Vec<String> = reader.headers()?.iter().map(|s| s.trim_start_matches('\u{feff}').trim().to_string()).collect();
        let cols: HashMap<String, usize> = headers.iter().enumerate().map(|(i,s)|(s.clone(),i)).collect();
        ensure!(cols.len()==headers.len(), "Duplicate CSV header in {}",path.display());
        for key in required { ensure!(cols.contains_key(*key), "{} missing column {}",path.display(),key); }
        let mut rows = Vec::new();
        for rec in reader.records() { rows.push(rec.with_context(||format!("Parsing {}",path.display()))?.iter().map(str::to_owned).collect()); }
        Ok(Self { headers, rows, cols })
    }
    pub fn get(&self, row: usize, key: &str) -> &str { self.cols.get(key).and_then(|&i| self.rows.get(row)?.get(i)).map(String::as_str).unwrap_or("") }
    pub fn has(&self, key: &str) -> bool { self.cols.contains_key(key) }
}
pub fn present(s: &str) -> bool { !matches!(s.trim().to_ascii_lowercase().as_str(), ""|"null"|"none"|"n/a"|"unknown"|"nan"|"-") }
pub fn display(s: &str) -> &str { if present(s) { s } else { "—" } }
pub fn numeric(s: &str) -> Option<f64> { let v = s.trim().parse::<f64>().ok()?; v.is_finite().then_some(v) }
pub fn bool_value(s: &str) -> Option<bool> { match s.trim().to_ascii_lowercase().as_str() {"true"|"1"|"yes"=>Some(true), "false"|"0"|"no"=>Some(false), _=>None} }
fn norm(s:&str)->String { s.trim().to_lowercase().replace('_'," ") }
pub fn title(s:&str)->String { s.replace(['_','-']," ") }
/// Only parse plain days or a two-ended numeric range. Years, prose and malformed ranges stay unknown.
pub fn days(s: &str) -> Option<(u32,u32)> {
    let s = s.trim().replace(['–','—'],"-").to_ascii_lowercase();
    let s = s.strip_suffix(" days").unwrap_or(&s).trim();
    let parts: Vec<_> = s.split('-').map(str::trim).collect();
    let a = parts.first()?.parse::<u32>().ok()?;
    let b = match parts.len() {1=>a,2=>parts[1].parse().ok()?,_=>return None};
    (a<=b && a>0 && b<=100_000).then_some((a,b))
}
pub fn zone_range(lo:&str,hi:&str)->Option<(u8,u8)> {
    let a=lo.trim().parse::<u8>().ok()?; let b=hi.trim().parse::<u8>().ok()?;
    (a>=1 && a<=b && b<=13).then_some((a,b))
}
pub fn tree(category:&str)->bool { matches!(category,"fruit-tree"|"nut-tree"|"ornamental-tree"|"shade-tree") }
/// Interpret only clear leading labels; combined requirements remain mixed, not false precision.
pub fn light(s:&str)->&'static str {
    let v=norm(s); if !present(&v) {return "Unknown";}
    let full=v.starts_with("full sun"); let partial=v.contains("partial sun")||v.contains("part sun")||v.contains("partial shade")||v.contains("part shade"); let shade=v.contains("full shade");
    if (full && (partial||shade)) || (partial&&shade) {"Mixed"} else if full {"Full sun"} else if v.starts_with("partial sun")||v.starts_with("part sun") {"Partial sun"} else if v.starts_with("partial shade")||v.starts_with("part shade") {"Partial shade"} else if v.starts_with("full shade") {"Full shade"} else {"Other / mixed"}
}
pub fn water(s:&str)->&'static str {
    let v=norm(s); if !present(&v) {return "Unknown";}
    // A descriptive sentence after a dash is preserved in the inspector, but a range is not silently collapsed.
    if v.starts_with("low to")||v.starts_with("low-moderate")||v.starts_with("low-medium")||v.starts_with("medium to")||v.starts_with("moderate to")||v.starts_with("moderate-high")||v.starts_with("medium-high") {return "Other / mixed";}
    if v.starts_with("low") {"Low"} else if v.starts_with("medium")||v.starts_with("moderate") {"Medium"} else if v.starts_with("high") {"High"} else {"Other / mixed"}
}
pub fn difficulty(s:&str)->&'static str { let v=norm(s); if !present(&v) {"Unknown"} else if v.contains(" to ")||v.contains("-") {"Other / mixed"} else if v=="easy"||v=="beginner" {"Easy"} else if v=="moderate"||v=="intermediate" {"Moderate"} else if v=="advanced"||v=="difficult" {"Difficult"} else {"Other / mixed"} }
pub fn month(s:&str)->Option<usize> { let v=s.trim().to_ascii_lowercase(); let long=["january","february","march","april","may","june","july","august","september","october","november","december"]; long.iter().position(|&m| v.as_str()==m || v.as_str()==&m[..3]) }
/// Reversed ranges are deliberately not interpreted: upstream contains ambiguous windows.
pub fn window(start:&str,end:&str)->Option<(usize,usize)> { let a=month(start)?; let b=month(end)?; (a<=b).then_some((a,b)) }

#[derive(Debug,Clone)]
pub struct Plant {pub id:String,pub key:String,pub slug:String,pub name:String,pub scientific:String,pub category:String,pub search:String,pub zones:Option<(u8,u8)>,pub light:&'static str,pub water:&'static str,pub difficulty:&'static str,pub container:Option<bool>,pub harvest:Option<(u32,u32)>}
#[derive(Debug,Default,Serialize)]
pub struct Report {pub counts:BTreeMap<String,usize>, pub unmatched:BTreeMap<String,usize>,pub conflicting_joins:BTreeMap<String,usize>,pub unknown_categories:usize,pub unknown_hardiness:usize,pub ambiguous_calendar_windows:usize,pub duplicate_calendar_zones:usize,pub snapshot:String}
#[derive(Debug)]
pub struct Database {pub directory:PathBuf,pub plants:Vec<Plant>,pub varieties:Table,pub categories:Table,pub zones:Table,pub calendar:Table,pub companions:Table,pub nutrition:Table,pub sources:Table,pub calendars:Vec<Vec<usize>>,pub companion_rows:Vec<Vec<usize>>,pub nutrition_rows:Vec<Vec<usize>>,pub source_rows:Vec<Vec<usize>>,pub category_names:BTreeMap<String,String>,pub report:Report}
fn link(table:&Table, ids:&HashMap<String,usize>, slugs:&HashMap<String,Vec<usize>>, plants:&[Plant])->(Vec<Vec<usize>>,usize,usize) {
    let mut result=vec![Vec::new();plants.len()]; let mut unmatched=0;let mut conflicts=0;
    for r in 0..table.rows.len() {let id=table.get(r,"variety_id").trim();let slug=table.get(r,"variety_slug").trim();let category=table.get(r,"category").trim();
        let idx=if present(id) {ids.get(id).copied()} else {slugs.get(slug).and_then(|v| {let mut choices=v.iter().copied().filter(|&i| !present(category)||plants[i].category==category);let i=choices.next()?;choices.next().is_none().then_some(i)})};
        if let Some(i)=idx {if (present(slug)&&plants[i].slug.as_str()!=slug) || (present(category)&&plants[i].category.as_str()!=category) {conflicts+=1;continue;} result[i].push(r);} else {unmatched+=1;}
    } (result,unmatched,conflicts)
}
impl Database {
    pub fn load(directory:&Path)->Result<Self> {
        let directory=std::path::absolute(if directory.join("varieties.csv").is_file(){directory.to_path_buf()} else {directory.join("data")})?;
        let rd=|name:&str,req:&[&str]|Table::read(&directory.join(format!("{name}.csv")),req);
        let varieties=rd("varieties",&["id","name","slug","category","scientific_name","usda_zone_min","usda_zone_max","sun_requirement","water_requirement","growing_difficulty","is_container_friendly","days_to_harvest"])?;
        let categories=rd("categories",&["slug","name"])?; let zones=rd("zones",&["zone_number"])?;
        let calendar=rd("planting_calendar",&["variety_id","variety_slug","usda_zone","indoor_sow_start","indoor_sow_end","outdoor_transplant_start","outdoor_transplant_end","direct_sow_start","direct_sow_end","harvest_start","harvest_end"])?;
        let companions=rd("companion_plants",&["variety_id","variety_slug","companion_name","relationship","reason"])?;
        let nutrition=rd("nutrition",&["variety_id","variety_slug","fdc_id"])?;let sources=rd("sources",&["variety_id","variety_slug","label","url","type"])?;
        ensure!(!varieties.rows.is_empty(),"No plant varieties in dataset");
        let mut report=Report::default();for (n,t) in FILES.iter().zip([&varieties,&categories,&zones,&calendar,&companions,&nutrition,&sources]){report.counts.insert((*n).to_string(),t.rows.len());}
        report.snapshot=std::fs::read_to_string(directory.join("SNAPSHOT.txt")).unwrap_or_else(|_|"Local CSV directory; commit not recorded".into()).trim().to_string();
        let category_names:BTreeMap<_,_>=(0..categories.rows.len()).map(|i|(categories.get(i,"slug").to_owned(),if present(categories.get(i,"plural_name")){categories.get(i,"plural_name")}else{categories.get(i,"name")}.to_owned())).collect();
        let mut ids=HashMap::new();let mut slugs:HashMap<String,Vec<usize>>=HashMap::new();let mut plants=Vec::with_capacity(varieties.rows.len());
        for i in 0..varieties.rows.len(){let get=|k|varieties.get(i,k);let id=get("id").trim().to_owned();let slug=get("slug").trim();let category=get("category").trim().to_owned();let name=get("name").to_owned();let scientific=get("scientific_name").to_owned();
            ensure!(present(&id)&&present(slug)&&present(&name),"Missing variety identity in row {}",i+2);
            ensure!(ids.insert(id.clone(),i).is_none(),"Duplicate variety id {}",id);slugs.entry(slug.to_string()).or_default().push(i);
            let zones=zone_range(get("usda_zone_min"),get("usda_zone_max"));if zones.is_none(){report.unknown_hardiness+=1;}if !category_names.contains_key(&category){report.unknown_categories+=1;}
            plants.push(Plant{id:id.clone(),key:format!("{category}/{slug}#{id}"),slug:slug.to_owned(),search:format!("{} {} {} {} {}",name,scientific,slug,category,get("description")).to_lowercase(),name,scientific,category,zones,light:light(get("sun_requirement")),water:water(get("water_requirement")),difficulty:difficulty(get("growing_difficulty")),container:bool_value(get("is_container_friendly")),harvest:days(get("days_to_harvest"))});
        }
        let mut join=|n:&str,t:&Table|{let(a,b,c)=link(t,&ids,&slugs,&plants);report.unmatched.insert(n.to_owned(),b);report.conflicting_joins.insert(n.to_owned(),c);a};
        let calendars=join("planting_calendar",&calendar);let companion_rows=join("companion_plants",&companions);let nutrition_rows=join("nutrition",&nutrition);let source_rows=join("sources",&sources);
        for rows in &calendars {let mut seen=BTreeSet::new();for &r in rows {if !seen.insert(calendar.get(r,"usda_zone")){report.duplicate_calendar_zones+=1;}
            for (_,k) in ACTIVITIES {let a=calendar.get(r,&format!("{k}_start"));let b=calendar.get(r,&format!("{k}_end"));if (present(a)||present(b))&&window(a,b).is_none(){report.ambiguous_calendar_windows+=1;}}
        }}
        Ok(Self{directory,plants,varieties,categories,zones,calendar,companions,nutrition,sources,calendars,companion_rows,nutrition_rows,source_rows,category_names,report})
    }
    pub fn category(&self,c:&str)->String { self.category_names.get(c).cloned().unwrap_or_else(||title(c)) }
    pub fn nutrition_value(&self,i:usize,key:&str)->Option<f64>{
        // Multiple distinct source values are ambiguous, not silently averaged.
        let mut vals=self.nutrition_rows[i].iter().filter_map(|&r|numeric(self.nutrition.get(r,key))).filter(|v|*v>=0.0);
        let first=vals.next()?;vals.all(|v|(v-first).abs()<1e-9).then_some(first)
    }
    pub fn active_month(&self,i:usize,z:u8,activity:usize,m:usize)->bool {
        let Some((_,k))=ACTIVITIES.get(activity) else {return false;}; self.calendars[i].iter().any(|&r| self.calendar.get(r,"usda_zone").parse::<u8>().ok()==Some(z) && window(self.calendar.get(r,&format!("{k}_start")),self.calendar.get(r,&format!("{k}_end"))).is_some_and(|(a,b)|a<=m&&m<=b))
    }
    pub fn month_counts(&self,selection:&[usize],z:u8)->[[usize;12];4]{ let mut counts=[[0;12];4]; for &i in selection {let mut mask=[[false;12];4];for &r in &self.calendars[i] {if self.calendar.get(r,"usda_zone").parse::<u8>().ok()!=Some(z){continue;}
            for (a,(_,k)) in ACTIVITIES.iter().enumerate(){if let Some((start,end))=window(self.calendar.get(r,&format!("{k}_start")),self.calendar.get(r,&format!("{k}_end"))){for m in start..=end{mask[a][m]=true;}}}}
            for a in 0..4 {for m in 0..12 {counts[a][m]+=mask[a][m] as usize;}}
        } counts }
    pub fn export(&self,path:&Path,selection:&[usize],safe_spreadsheet:bool)->Result<()> {
        let source=self.directory.canonicalize()?;
        let target=if path.exists(){path.canonicalize()?}else{let parent=path.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or_else(||Path::new("."));parent.canonicalize()?.join(path.file_name().context("Output file name required")?)};
        ensure!(!target.starts_with(&source),"Choose an output file outside the source dataset directory");
        let mut w=csv::Writer::from_path(path)?;w.write_record(&self.varieties.headers)?;for &i in selection {let row=&self.varieties.rows[i];if safe_spreadsheet {w.write_record(row.iter().map(|v| spreadsheet_safe(v)))?;}else{w.write_record(row)?;}}w.flush()?;Ok(())
    }
}
pub fn spreadsheet_safe(s:&str)->String {if (s.starts_with('\t')||s.starts_with('\r')||matches!(s.trim_start().chars().next(),Some('='|'+'|'-'|'@')))&&numeric(s).is_none(){format!("'{s}")}else{s.to_owned()}}
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct Filters {pub search:String,pub soil:String,pub season:String,pub category:String,pub trees:bool,pub zone:u8,pub light:String,pub water:String,pub difficulty:String,pub container:bool,pub max_days:u32,pub has_nutrition:bool,pub has_sources:bool,pub favorites:bool,pub month:Option<(u8,usize,usize)>}
impl Filters {
    pub fn matches(&self,db:&Database,i:usize,favs:&BTreeSet<String>)->bool {let p=&db.plants[i];
        let tokens=self.search.to_lowercase();tokens.split_whitespace().all(|q|p.search.contains(q)) && (self.soil.trim().is_empty()||db.varieties.get(i,"soil_type").to_lowercase().contains(&self.soil.trim().to_lowercase())) && (self.season.trim().is_empty()||db.varieties.get(i,"growing_season").to_lowercase().contains(&self.season.trim().to_lowercase())) && (self.category.is_empty()||p.category==self.category) && (!self.trees||tree(&p.category)) && (self.zone==0||p.zones.is_some_and(|(a,b)|a<=self.zone&&self.zone<=b)) && (self.light.is_empty()||self.light==p.light) && (self.water.is_empty()||self.water==p.water) && (self.difficulty.is_empty()||self.difficulty==p.difficulty) && (!self.container||p.container==Some(true)) && (self.max_days==0||p.harvest.is_some_and(|(_,b)|b<=self.max_days)) && (!self.has_nutrition||!db.nutrition_rows[i].is_empty()) && (!self.has_sources||!db.source_rows[i].is_empty()) && (!self.favorites||favs.contains(&p.key)) && self.month.is_none_or(|(z,a,m)|db.active_month(i,z,a,m))
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Sort {Name,Category,Zone,Light,Water,Difficulty,Harvest,Match,Protein,Fiber}
pub fn match_score(p:&Plant)->usize {(p.difficulty=="Easy") as usize+(p.water=="Low") as usize+(p.container==Some(true)) as usize}
pub fn sort_indices(db:&Database,rows:&mut[usize],sort:Sort,desc:bool){use std::cmp::Ordering;rows.sort_by(|&a,&b|{let x=&db.plants[a];let y=&db.plants[b];let opt=|a:Option<f64>,b:Option<f64>|match(a,b){(Some(a),Some(b))=>Some(a.total_cmp(&b)),(None,None)=>Some(Ordering::Equal),(Some(_),None)=>None,(None,Some(_))=>None};let numbers=match sort{Sort::Harvest=>Some((x.harvest.map(|(_,v)|v as f64),y.harvest.map(|(_,v)|v as f64))),Sort::Zone=>Some((x.zones.map(|(v,_)|v as f64),y.zones.map(|(v,_)|v as f64))),Sort::Protein=>Some((db.nutrition_value(a,"protein_g"),db.nutrition_value(b,"protein_g"))),Sort::Fiber=>Some((db.nutrition_value(a,"fiber_g"),db.nutrition_value(b,"fiber_g"))),_=>None};let order=if let Some((a,b))=numbers{match opt(a,b){Some(o)=>if desc{o.reverse()}else{o},None=>return if a.is_none(){Ordering::Greater}else{Ordering::Less}}}else{let o=match sort{Sort::Name=>x.name.to_lowercase().cmp(&y.name.to_lowercase()),Sort::Category=>x.category.cmp(&y.category),Sort::Light=>x.light.cmp(y.light),Sort::Water=>x.water.cmp(y.water),Sort::Difficulty=>x.difficulty.cmp(y.difficulty),Sort::Match=>match_score(x).cmp(&match_score(y)),_=>Ordering::Equal};if desc{o.reverse()}else{o}};order.then_with(||x.id.cmp(&y.id))});}
