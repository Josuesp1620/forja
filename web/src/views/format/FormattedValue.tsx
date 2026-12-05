import { useTranslation } from 'react-i18next'
import type { FieldDescription, FieldValue } from '../../api/types'
import { useLocaleTag } from '../../hooks/useLocaleTag'
import { Checkbox } from '../../ui/Checkbox'
import { formatFieldText } from './formatFieldText'

export function FormattedValue({ value, field }: { value: FieldValue | undefined; field: FieldDescription }) {
  const { t } = useTranslation()
  const localeTag = useLocaleTag()

  if (field.type === 'boolean') {
    return <Checkbox checked={Boolean(value)} disabled aria-label={field.string} readOnly />
  }
  return <>{formatFieldText(value, field, localeTag, t)}</>
}
