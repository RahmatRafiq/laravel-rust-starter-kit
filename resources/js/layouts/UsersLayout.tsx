import { usePage } from '@inertiajs/react';
import { ShieldCheck, Users } from 'lucide-react';
import type { ReactNode } from 'react';

import SectionLayout, { type SectionNavItem } from '@/layouts/SectionLayout';

export default function UsersLayout({ title, children }: { title: string; children: ReactNode }) {
    const { auth } = usePage().props;

    const nav: SectionNavItem[] = [
        ...(auth.permissions.users.manage ? [{ label: 'Users', href: '/users', icon: Users }] : []),
        ...(auth.permissions.users.manage_roles ? [{ label: 'Roles', href: '/users/roles', icon: ShieldCheck }] : []),
    ];

    return (
        <SectionLayout
            title={title}
            heading="Users"
            description="Manage user accounts and the roles assigned to them."
            nav={nav}
        >
            {children}
        </SectionLayout>
    );
}
