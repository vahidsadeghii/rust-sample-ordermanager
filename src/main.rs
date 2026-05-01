pub mod engine;
pub mod order_handler;
pub mod util;

use std::error::Error;

use order_handler::order_book::create_order;
use util::stream::process_file;

use crate::engine::order_engine::OrdereEngine;

fn main() -> Result<(), Box<dyn Error>> {
    let records =
        process_file("/Users/vsadeghi/Projects/fun/order-book-rust/ordermanager/order.csv");

    println!("\n{:?}", records);
    let orders = create_order(records?);
    println!("\n{:?}", orders);

    let mut engine = OrdereEngine::new();
    engine.start();

    for order in orders {
        let _ = engine.submit_order(order);
    }
    let handle = engine.stop();
    handle.unwrap().join().unwrap();

    println!("\n Best Bid Price: {}", engine.best_bids_price());
    println!("\n Best Ask Price: {}", engine.best_asks_price());

    Ok(())
}
