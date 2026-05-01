use std::path::Path;

use csv::Reader;
use serde::Deserialize;

#[derive(Debug, Deserialize, Default)]
pub struct Record {
    pub(crate) order_id: u32,
    pub(crate) volume: u32,
    pub(crate) price: u64,
    pub(crate) side: String,
}

impl Record {
    pub fn build(self) -> Record {
        Record {
            order_id: self.order_id,
            volume: self.volume,
            price: self.price,
            side: self.side,
        }
    }
}

pub fn process_file(file_path: &str) -> Result<Vec<Record>, std::io::Error> {
    // let file_path: &str = "/Users/vsadeghi/Projects/fun/order-book-rust/ordermanager/order.csv";
    let path = Path::new(file_path);

    if !path.exists() {
        eprintln!("❌ File not found: {}", file_path);
        if let Some(parent) = path.parent() {
            eprintln!("Contents of {:?}:", parent);
            for entry in std::fs::read_dir(parent)? {
                let entry = entry?;
                eprintln!("  {}", entry.file_name().to_string_lossy());
            }
        }
        std::process::exit(1);
    }

    let mut rdr = Reader::from_path(file_path)?;
    let mut records: Vec<Record> = Vec::new();

    for result in rdr.deserialize() {
        let record: Record = result?;

        records.push(record);
    }

    Ok(records)
}
