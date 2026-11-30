use rs_dbc::Dbc;
use std::error::Error;
use std::fs::File;
use std::io::Read;

pub fn load_dbc(path: &str) -> Result<Dbc, Box<dyn Error>> {
    let mut file = File::open(path)?;
    let mut buffer = vec![];
    file.read_to_end(&mut buffer)?;
    Dbc::from_slice_lossy(&buffer)
        .map_err(|e| format!("Failed to parse DBC file '{}': {:?}", path, e).into())
}
