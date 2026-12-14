import { submitOrder } from '../../services/order-service.js';
import { CartView } from '../components';
export const checkout = () => [submitOrder(), new CartView()];
