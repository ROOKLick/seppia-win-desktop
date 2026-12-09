import { createRoot } from 'react-dom/client';
import './styles/kit/tokens.css';
import './styles/kit/components.css';
import './styles/app.css';
import { App } from './app/App';

const el = document.getElementById('root');
if (el) createRoot(el).render(<App />);