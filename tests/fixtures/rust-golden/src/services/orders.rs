use super::pricing;
use crate::domain::Order;

pub const LIMIT: u32 = 10;

pub fn total(order: &Order) -> u32 {
    pricing::price(order.items)
}
