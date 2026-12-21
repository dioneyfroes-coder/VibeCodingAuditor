use crate::application::create_usecase::CreateOrderService;
use crate::domain::order::OrderEntity;
use crate::types::OrderId;

pub struct HttpAdapter;

impl HttpAdapter {
    pub fn handle(&self, _service: CreateOrderService, _order: OrderEntity) {}
}
