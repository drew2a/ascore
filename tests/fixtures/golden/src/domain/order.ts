import { Cart } from './cart.js';
import { Product } from './product.js';
export class Order {
  cart = new Cart();
  total(): number {
    return this.cart.add(new Product(3));
  }
}
