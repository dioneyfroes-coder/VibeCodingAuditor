mod adapters;
mod application;
mod domain;
mod types;

use crate::adapters::http::HttpAdapter;
use crate::application::create_usecase::CreateOrderService;

fn main() {
    let _service = CreateOrderService;
    let _adapter = HttpAdapter;
}
