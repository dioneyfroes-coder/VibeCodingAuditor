const recurso = 'users';

export async function load() {
  await fetch(`/api/${recurso}`);
  await fetch('/api/' + recurso);
}
