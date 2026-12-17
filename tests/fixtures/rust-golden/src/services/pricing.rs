use super::orders::LIMIT;
use crate::domain::money::Euro;
use crate::repo::prices;

pub fn price(items: u32) -> u32 {
    let _currency = Euro;
    prices::all().get(&items).copied().unwrap_or(LIMIT)
}
