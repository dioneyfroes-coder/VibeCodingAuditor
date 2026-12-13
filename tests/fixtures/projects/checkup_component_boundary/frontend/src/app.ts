import { queryUser } from '../../backend/src/db';

export function loadUser() {
  return queryUser();
}
