export async function health() {
  await fetch('/health');
}
