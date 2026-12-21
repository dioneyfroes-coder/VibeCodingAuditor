// interface: porta de dominio
pub trait OrderRepository {
    fn find(&self, id: u64);
}
