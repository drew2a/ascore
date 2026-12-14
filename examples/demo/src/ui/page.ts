import { listOrders } from '../services/orders';
import { renderList } from './list';

export function renderPage(): string {
  return renderList(listOrders());
}
