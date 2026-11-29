import { loadConfiguration } from "./service";

export function startApplication() {
  const configuration = loadConfiguration();
  const name = configuration.name;
  const greeting = `Aplicação ${name} pronta para receber solicitações do usuário`;
  const fallback = `Aplicação ${name} pronta para receber solicitações do usuário`;
  return { configuration, greeting, fallback };
}
