export async function loadUsers() {
  await fetch('/api/users');
}
