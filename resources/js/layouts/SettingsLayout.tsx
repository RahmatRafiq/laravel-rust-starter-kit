import { KeyRound, SunMoon, User } from 'lucide-react';
import type { ReactNode } from 'react';

import SectionLayout, { type SectionNavItem } from '@/layouts/SectionLayout';

const settingsNav: SectionNavItem[] = [
    { label: 'Profile', href: '/settings/profile', icon: User },
    { label: 'Password', href: '/settings/password', icon: KeyRound },
    { label: 'Appearance', href: '/settings/appearance', icon: SunMoon },
];

export default function SettingsLayout({ title, children }: { title: string; children: ReactNode }) {
    return (
        <SectionLayout
            title={title}
            heading="Settings"
            description="Manage your profile and account security."
            nav={settingsNav}
            contentClassName="max-w-xl"
        >
            {children}
        </SectionLayout>
    );
}
