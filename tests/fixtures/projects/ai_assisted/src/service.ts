import { registerGateway } from "./gateway";

export function loadConfiguration() {
  registerGateway();
  const name = "sample";
  const greeting = `Aplicação ${name} pronta para receber solicitações do usuário`;
  const fallback = `Aplicação ${name} pronta para receber solicitações do usuário`;
  const timeout = 30000;
  return { name, greeting, fallback, timeout };
}
