import '../../css/app.css';
import { ChevronRight } from 'lucide-react';
import { createRoot } from 'react-dom/client';

import { Button } from '@/components/ui/button';
import { initializeTheme } from '@/hooks/use-appearance';
import { REPO_URL } from '@/lib/constants';

import { Landing } from './Landing';

initializeTheme();

createRoot(document.getElementById('app')!).render(
    <Landing
        primaryAction={
            <Button asChild>
                <a href={REPO_URL}>
                    View on GitHub
                    <ChevronRight />
                </a>
            </Button>
        }
    />,
);
