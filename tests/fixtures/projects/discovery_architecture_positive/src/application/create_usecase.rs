use crate::domain::order::{OrderEntity, OrderPolicy};
use crate::types::OrderId;

pub struct CreateOrderService;

impl CreateOrderService {
    pub fn execute(&self, _order: OrderEntity, _policy: OrderPolicy) {}
}
