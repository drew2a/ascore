pub trait Currency {
    fn code(&self) -> &str;
}

pub struct Euro;
