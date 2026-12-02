import { AppearanceTabs } from '@/components/AppearanceToggle';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import SettingsLayout from '@/layouts/SettingsLayout';

export default function Appearance() {
    return (
        <SettingsLayout title="Appearance settings">
            <div className="flex flex-col gap-6">
                <Card>
                    <CardHeader>
                        <CardTitle>Appearance</CardTitle>
                        <CardDescription>Choose light, dark, or match your system preference.</CardDescription>
                    </CardHeader>
                    <CardContent>
                        <AppearanceTabs />
                    </CardContent>
                </Card>
            </div>
        </SettingsLayout>
    );
}
