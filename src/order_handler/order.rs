use std::str::FromStr;

#[derive(Debug, PartialEq, Clone)]
pub enum OrderSide {
    BUY,
    SELL,
}

impl FromStr for OrderSide {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "buy" => Ok(OrderSide::BUY),
            "sell" => Ok(OrderSide::SELL),
            _ => Err(format!("`{}` not valid value", s)),
        }
    }
}

#[derive(Debug, Clone)]
pub enum OrderStatus {
    SUBMITTED,
    PARTIALMATCHED,
    FULLMATCHED,
}

#[derive(Debug, Clone)]
pub struct Order {
    pub order_id: u32,
    pub request_date: u64,
    pub volume: u32,
    pub price: u64,
    pub side: OrderSide,
    pub matched_volume: u32,
    pub status: OrderStatus,
}

impl Order {
    pub fn remaining_volume(&self) -> u32 {
        self.volume - self.matched_volume
    }

    pub fn update_status(&mut self) {
        self.status = match self.volume - self.matched_volume {
            0 => OrderStatus::FULLMATCHED,
            v if v == self.volume => OrderStatus::SUBMITTED,
            _ => OrderStatus::PARTIALMATCHED,
        }
    }

    pub fn fill(&mut self, volume: u32) {
        self.matched_volume += volume;
        self.update_status();
    }
}
