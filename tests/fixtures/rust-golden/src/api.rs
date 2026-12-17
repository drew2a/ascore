use crate::Order;
use crate::services::orders;

pub fn checkout(items: u32) -> u32 {
    orders::total(&Order { items })
}
