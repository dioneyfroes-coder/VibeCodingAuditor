export function firstPath() {
  const configuration = readConfigurationFromEnvironment();
  const timeout = configureRetryPolicyForNetworkCalls();
  const message = formatStartupMessageForApplication();
  return { configuration, timeout, message };
}
