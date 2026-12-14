import { Order } from '../domain/order.js';
import { openDb } from '../infra/db.js';
export async function submitOrder(): Promise<number> {
  openDb();
  const { addProduct } = await import('./cart-service.js');
  return new Order().total() + addProduct(2);
}
