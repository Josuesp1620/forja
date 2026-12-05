import { useTranslation } from 'react-i18next'

/** BCP 47 tag for Intl formatting, derived from the active UI language. */
export function useLocaleTag(): string {
  const { i18n } = useTranslation()
  return i18n.language === 'en' ? 'en-US' : 'es-PE'
}
