import { useEffect, useRef, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { Icon } from '../../ui/Icon'
import { inputClassName } from '../../ui/inputClassName'

const searchDelayMilliseconds = 300

export function SearchBox({ initialText, onSearch }: { initialText: string; onSearch: (text: string) => void }) {
  const { t } = useTranslation()
  const [text, setText] = useState(initialText)
  const pendingSearch = useRef<number | undefined>(undefined)

  useEffect(() => () => window.clearTimeout(pendingSearch.current), [])

  const scheduleSearch = (nextText: string) => {
    setText(nextText)
    window.clearTimeout(pendingSearch.current)
    pendingSearch.current = window.setTimeout(() => onSearch(nextText), searchDelayMilliseconds)
  }

  return (
    <label className="relative block w-full sm:max-w-80">
      <span className="sr-only">{t('search.label')}</span>
      <Icon name="search" className="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-ink-subtle" />
      <input
        type="search"
        value={text}
        onChange={(event) => scheduleSearch(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === 'Enter') {
            window.clearTimeout(pendingSearch.current)
            onSearch(text)
          }
        }}
        placeholder={t('search.placeholder')}
        className={inputClassName(false, 'h-8 pl-8')}
      />
    </label>
  )
}
