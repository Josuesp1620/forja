import { useTranslation } from 'react-i18next'
import type { Blocker } from 'react-router-dom'
import { Button } from '../../ui/Button'
import { Dialog } from '../../ui/Dialog'

export function UnsavedChangesDialog({ blocker }: { blocker: Blocker }) {
  const { t } = useTranslation()
  const stay = () => blocker.reset?.()
  return (
    <Dialog
      open={blocker.state === 'blocked'}
      title={t('form.unsavedTitle')}
      onClose={stay}
      footer={
        <>
          <Button onClick={stay} autoFocus>
            {t('form.stay')}
          </Button>
          <Button variant="danger" onClick={() => blocker.proceed?.()}>
            {t('form.leaveWithoutSaving')}
          </Button>
        </>
      }
    >
      <p>{t('form.unsavedMessage')}</p>
    </Dialog>
  )
}
