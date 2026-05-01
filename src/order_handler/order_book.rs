use std::cmp::min;
use std::collections::BTreeMap;

use crate::order_handler::order::Order;
use crate::order_handler::order::OrderSide;
use crate::order_handler::order::OrderStatus;
use crate::util::stream::Record;

#[derive(Debug, Clone)]
pub struct OrderBook {
    bids: BTreeMap<u64, Vec<Order>>,
    asks: BTreeMap<u64, Vec<Order>>,
    update_date: u64,
    count: u32,
}

impl OrderBook {
    pub fn new() -> Self {
        Self {
            bids: BTreeMap::new(),
            asks: BTreeMap::new(),
            update_date: 0,
            count: 0,
        }
    }

    pub fn process_order(&mut self, order: &mut Order) {
        match order.side {
            OrderSide::BUY => self.process_buy_order(order),
            OrderSide::SELL => self.process_sell_order(order),
        }

        self.count += 1;
        self.update_date = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
    }

    fn process_buy_order(&mut self, order: &mut Order) {
        if !self.asks.is_empty() {
            if let Some((&best_ask_price, best_asks)) = self.asks.iter_mut().next() {
                if order.price >= best_ask_price {
                    let mut i = 0;
                    while i < best_asks.len() && order.remaining_volume() > 0 {
                        let fill_volume =
                            min(order.remaining_volume(), best_asks[i].remaining_volume());

                        order.fill(fill_volume);
                        best_asks[i].fill(fill_volume);

                        if best_asks[i].remaining_volume() == 0 {
                            best_asks.remove(i);
                        } else {
                            i += 1;
                        }
                    }

                    if best_asks.is_empty() {
                        self.asks.remove(&best_ask_price);
                    }
                }
            }
        }

        if order.remaining_volume() > 0 {
            self.add_to_bids(order.clone());
        }
    }

    fn process_sell_order(&mut self, order: &mut Order) {
        if !self.bids.is_empty() {
            if let Some((&best_bids_price, best_bids)) = self.bids.iter_mut().rev().next() {
                if order.price <= best_bids_price {
                    let mut i = 0;
                    while i < best_bids.len() && order.remaining_volume() > 0 {
                        let fill_volume =
                            min(order.remaining_volume(), best_bids[i].remaining_volume());
                        order.fill(fill_volume);
                        best_bids[i].fill(fill_volume);

                        if best_bids[i].remaining_volume() == 0 {
                            best_bids.remove(i);
                        } else {
                            i += 1;
                        }
                    }

                    if best_bids.is_empty() {
                        self.bids.remove(&best_bids_price);
                    }
                }
            }
        }

        if order.remaining_volume() > 0 {
            self.add_to_asks(order.clone());
        }
    }

    fn add_to_bids(&mut self, order: Order) {
        self.bids
            .entry(order.price)
            .or_insert_with(Vec::new)
            .push(order);
    }

    fn add_to_asks(&mut self, order: Order) {
        self.asks
            .entry(order.price)
            .or_insert_with(Vec::new)
            .push(order);
    }

    pub fn best_bid_price(self) -> u64 {
        if let Some((&key, _value)) = self.bids.iter().rev().next() {
            return key;
        }

        return 0;
    }

    pub fn best_ask_price(self) -> u64 {
        if let Some((&key, _value)) = self.asks.iter().next() {
            return key;
        }

        return 0;
    }
}

pub fn create_order(records: Vec<Record>) -> Vec<Order> {
    let mut orders: Vec<Order> = Vec::new();

    for record in records {
        let order = Order {
            order_id: record.order_id,
            volume: record.volume,
            price: record.price,
            side: record.side.parse().unwrap(),
            matched_volume: 0,
            status: OrderStatus::SUBMITTED,
            request_date: 0,
        };

        orders.push(order);
    }

    orders
}
