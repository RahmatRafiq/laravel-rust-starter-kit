import { FileText, Tags } from 'lucide-react';
import type { ReactNode } from 'react';

import SectionLayout, { type SectionNavItem } from '@/layouts/SectionLayout';

const postsNav: SectionNavItem[] = [
    { label: 'Posts', href: '/posts', icon: FileText },
    { label: 'Categories', href: '/categories', icon: Tags },
];

export default function PostsLayout({ title, children }: { title: string; children: ReactNode }) {
    return (
        <SectionLayout
            title={title}
            heading="Posts"
            description="Demo CRUD showcasing soft deletes, restore, categories, and server-side data tables."
            nav={postsNav}
        >
            {children}
        </SectionLayout>
    );
}
