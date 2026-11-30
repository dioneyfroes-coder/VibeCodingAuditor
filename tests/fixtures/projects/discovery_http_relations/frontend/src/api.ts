export async function loadUsers() {
  await fetch('/api/users');
  await fetch('/api/users', { method: 'POST' });
  await fetch('https://example.com/status');
  const path = '/api/' + name;
  await fetch(path);
  await fetch('/api/missing');
}
