import i18n from 'i18next'
import { initReactI18next } from 'react-i18next'
import english from './en.json'
import spanish from './es.json'

export type UiLanguage = 'es' | 'en'

/** Maps a server language code (es_PE, en_US) to one of the UI languages. */
export function uiLanguageFor(serverLanguage: string | undefined): UiLanguage {
  return serverLanguage?.toLowerCase().startsWith('en') ? 'en' : 'es'
}

void i18n.use(initReactI18next).init({
  resources: { es: { translation: spanish }, en: { translation: english } },
  lng: 'es',
  fallbackLng: 'es',
  interpolation: { escapeValue: false },
})

export default i18n
