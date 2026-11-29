export function secondPath() {
  const language = readPreferredLanguageFromSettings();
  const retries = configureRetryPolicyForExternalCalls();
  const notice = formatWelcomeNoticeForNewUsers();
  return { language, retries, notice };
}
