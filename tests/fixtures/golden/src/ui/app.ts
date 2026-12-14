import { Header, CartView } from './components';
import { addProduct } from '@/services/cart-service';
export class App {
  header = new Header();
  view = new CartView();
  add(): number {
    return addProduct(1);
  }
}
