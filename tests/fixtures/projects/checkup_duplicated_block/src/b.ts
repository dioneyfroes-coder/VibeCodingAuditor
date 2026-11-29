export function secondPath() {
  const configuration = readConfigurationFromEnvironment();
  const timeout = configureRetryPolicyForNetworkCalls();
  const message = formatStartupMessageForApplication();
  return { configuration, timeout, message };
}
