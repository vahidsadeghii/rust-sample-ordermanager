use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

use crate::order_handler::order::Order;
use crate::order_handler::order_book::OrderBook;
use crossbeam_queue::ArrayQueue;

#[derive(Debug)]
pub struct OrdereEngine {
    queue: Arc<ArrayQueue<Order>>,
    stop_flag: Arc<AtomicBool>,
    worker_handle: Option<JoinHandle<()>>,
    order_book: Arc<Mutex<OrderBook>>,
}

impl OrdereEngine {
    const QUEUE_CAPACITY: usize = 100000;

    pub fn new() -> Self {
        OrdereEngine {
            queue: Arc::new(ArrayQueue::new(Self::QUEUE_CAPACITY)),
            stop_flag: Arc::new(AtomicBool::new(false)),
            worker_handle: None,
            order_book: Arc::new(Mutex::new(OrderBook::new())),
        }
    }

    pub fn start(&mut self) {
        let queue = Arc::clone(&self.queue);
        let stop_flag = Arc::clone(&self.stop_flag);
        let order_book = Arc::clone(&self.order_book);

        let handle = thread::spawn(move || {
            loop {
                match queue.pop() {
                    Some(mut order) => {
                        if let Ok(mut guard) = order_book.lock() {
                            guard.process_order(&mut order);
                        }
                    }

                    None => {
                        if stop_flag.load(Ordering::Relaxed) {
                            break;
                        }

                        thread::sleep(Duration::from_micros(100));
                    }
                }
            }
        });

        self.worker_handle = Some(handle);
    }

    pub fn submit_order(&self, order: Order) -> Result<(), ()> {
        self.queue.push(order).map_err(|_| ())
    }

    pub fn stop(&mut self) -> Option<JoinHandle<()>> {
        self.stop_flag.store(true, Ordering::Relaxed);
        self.worker_handle.take()
    }

    pub fn best_bids_price(&mut self) -> u64 {
        if let Ok(guard) = self.order_book.lock() {
            return guard.clone().best_bid_price();
        }

        return 0;
    }

    pub fn best_asks_price(&mut self) -> u64 {
        if let Ok(guard) = self.order_book.lock() {
            return guard.clone().best_ask_price();
        }

        return 0;
    }
}
