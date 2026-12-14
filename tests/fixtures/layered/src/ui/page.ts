import { renderButton } from './button.js';
import { addProduct } from '../services/cart-service.js';
import { listProducts } from '../services/catalog-service.js';
export function page(): string {
  return renderButton(String(addProduct(1))) + listProducts().length;
}
