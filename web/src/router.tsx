import { createBrowserRouter } from 'react-router-dom'
import { ActionPage } from './pages/ActionPage'
import { FormPage } from './pages/FormPage'
import { HomePage } from './pages/HomePage'
import { LoginPage } from './pages/LoginPage'
import { NotFoundPage } from './pages/NotFoundPage'
import { AppShell } from './shell/AppShell'
import { RequireSession } from './shell/RequireSession'

export const router = createBrowserRouter([
  { path: '/login', element: <LoginPage /> },
  {
    element: <RequireSession />,
    children: [
      {
        element: <AppShell />,
        children: [
          { index: true, element: <HomePage /> },
          { path: 'action/:actionId', element: <ActionPage /> },
          { path: 'action/:actionId/new', element: <FormPage /> },
          { path: 'action/:actionId/:recordId', element: <FormPage /> },
          { path: '*', element: <NotFoundPage /> },
        ],
      },
    ],
  },
])
