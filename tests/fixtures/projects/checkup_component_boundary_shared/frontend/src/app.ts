import { readUser } from '../../shared/src/api';

export function loadUser() {
  return readUser();
}
