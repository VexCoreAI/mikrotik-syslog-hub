import { Head, useForm } from '@inertiajs/react';
import AppLayout from '../layouts/AppLayout';

interface SettingsProps {
    settings: Record<string, string>;
}

export default function Settings({ settings }: SettingsProps) {
    const form = useForm({
        waha_enabled: settings.waha_enabled === '1',
        waha_url: settings.waha_url ?? '',
        waha_api_key: settings.waha_api_key ?? '',
        waha_session: settings.waha_session ?? 'default',
        waha_dedup_seconds: Number(settings.waha_dedup_seconds ?? 120),
        waha_group_critical: settings.waha_group_critical ?? '',
        waha_group_change: settings.waha_group_change ?? '',
        waha_group_login_fail: settings.waha_group_login_fail ?? '',
        waha_group_syslog: settings.waha_group_syslog ?? '',
        zabbix_enabled: settings.zabbix_enabled === '1',
        zabbix_host: settings.zabbix_host ?? '',
        zabbix_port: Number(settings.zabbix_port ?? 10051),
        gateway_enabled: settings.gateway_enabled === '1',
        gateway_url: settings.gateway_url ?? '',
        gateway_token: settings.gateway_token ?? '',
        gateway_kinds: settings.gateway_kinds ?? 'critical,login_fail',
        primary_tz_label: settings.primary_tz_label ?? 'WIB',
        primary_tz_offset_hours: Number(settings.primary_tz_offset_hours ?? 7),
        secondary_tz_label: settings.secondary_tz_label ?? 'WIT',
        secondary_tz_offset_hours: Number(settings.secondary_tz_offset_hours ?? 9),
    });

    const testForm = useForm({
        chat_id: '',
    });

    const testGatewayForm = useForm({});

    const handleSave = (e: React.FormEvent) => {
        e.preventDefault();
        form.post('/settings');
    };

    const handleTestWaha = (e: React.FormEvent) => {
        e.preventDefault();
        testForm.post('/settings/test-waha');
    };

    const handleTestGateway = (e: React.FormEvent) => {
        e.preventDefault();
        testGatewayForm.post('/settings/test-gateway');
    };

    return (
        <AppLayout>
            <Head title="Settings · MikroTik Syslog Hub" />

            <div className="max-w-3xl space-y-6">
                <form onSubmit={handleSave} className="space-y-6">
                    <div className="rounded-xl border border-slate-800 bg-slate-900 p-5 space-y-4">
                        <div className="flex items-center justify-between">
                            <div>
                                <h2 className="text-base font-semibold">WhatsApp Relay (WAHA)</h2>
                                <p className="text-xs text-slate-400">
                                    Forward parsed syslog alerts and config changes to WhatsApp groups
                                </p>
                            </div>
                            <label className="flex items-center gap-2 text-sm">
                                <input
                                    type="checkbox"
                                    checked={form.data.waha_enabled}
                                    onChange={(e) => form.setData('waha_enabled', e.target.checked)}
                                />
                                Enabled
                            </label>
                        </div>

                        <div className="grid sm:grid-cols-2 gap-3">
                            <div>
                                <label className="block text-xs text-slate-400 mb-1">WAHA Base URL</label>
                                <input
                                    type="url"
                                    value={form.data.waha_url}
                                    onChange={(e) => form.setData('waha_url', e.target.value)}
                                    placeholder="http://waha:3000"
                                    className="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm"
                                />
                            </div>
                            <div>
                                <label className="block text-xs text-slate-400 mb-1">WAHA API Key</label>
                                <input
                                    type="password"
                                    value={form.data.waha_api_key}
                                    onChange={(e) => form.setData('waha_api_key', e.target.value)}
                                    className="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm"
                                />
                            </div>
                            <div>
                                <label className="block text-xs text-slate-400 mb-1">Session Name</label>
                                <input
                                    type="text"
                                    value={form.data.waha_session}
                                    onChange={(e) => form.setData('waha_session', e.target.value)}
                                    className="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm"
                                />
                            </div>
                            <div>
                                <label className="block text-xs text-slate-400 mb-1">Dedup Window (seconds)</label>
                                <input
                                    type="number"
                                    value={form.data.waha_dedup_seconds}
                                    onChange={(e) => form.setData('waha_dedup_seconds', Number(e.target.value))}
                                    className="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm"
                                />
                            </div>
                        </div>

                        <div className="grid sm:grid-cols-2 gap-3 pt-2 border-t border-slate-800">
                            <div>
                                <label className="block text-xs text-slate-400 mb-1">Critical / Reboot Chat ID</label>
                                <input
                                    type="text"
                                    value={form.data.waha_group_critical}
                                    onChange={(e) => form.setData('waha_group_critical', e.target.value)}
                                    placeholder="120363...@g.us"
                                    className="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm"
                                />
                            </div>
                            <div>
                                <label className="block text-xs text-slate-400 mb-1">Config Change Chat ID</label>
                                <input
                                    type="text"
                                    value={form.data.waha_group_change}
                                    onChange={(e) => form.setData('waha_group_change', e.target.value)}
                                    placeholder="120363...@g.us"
                                    className="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm"
                                />
                            </div>
                            <div>
                                <label className="block text-xs text-slate-400 mb-1">Login Fail Chat ID</label>
                                <input
                                    type="text"
                                    value={form.data.waha_group_login_fail}
                                    onChange={(e) => form.setData('waha_group_login_fail', e.target.value)}
                                    placeholder="120363...@g.us"
                                    className="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm"
                                />
                            </div>
                            <div>
                                <label className="block text-xs text-slate-400 mb-1">Generic Syslog Chat ID</label>
                                <input
                                    type="text"
                                    value={form.data.waha_group_syslog}
                                    onChange={(e) => form.setData('waha_group_syslog', e.target.value)}
                                    placeholder="120363...@g.us"
                                    className="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm"
                                />
                            </div>
                        </div>
                    </div>

                    <div className="rounded-xl border border-slate-800 bg-slate-900 p-5 space-y-4">
                        <div className="flex items-center justify-between">
                            <div>
                                <h2 className="text-base font-semibold">Zabbix Trapper Forwarding</h2>
                                <p className="text-xs text-slate-400">
                                    Send enriched events to Zabbix items (mikrotik.syslog.event / alert)
                                </p>
                            </div>
                            <label className="flex items-center gap-2 text-sm">
                                <input
                                    type="checkbox"
                                    checked={form.data.zabbix_enabled}
                                    onChange={(e) => form.setData('zabbix_enabled', e.target.checked)}
                                />
                                Enabled
                            </label>
                        </div>

                        <div className="grid sm:grid-cols-2 gap-3">
                            <div>
                                <label className="block text-xs text-slate-400 mb-1">Zabbix Server / Proxy Host</label>
                                <input
                                    type="text"
                                    value={form.data.zabbix_host}
                                    onChange={(e) => form.setData('zabbix_host', e.target.value)}
                                    placeholder="zabbix-server"
                                    className="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm"
                                />
                            </div>
                            <div>
                                <label className="block text-xs text-slate-400 mb-1">Trapper Port</label>
                                <input
                                    type="number"
                                    value={form.data.zabbix_port}
                                    onChange={(e) => form.setData('zabbix_port', Number(e.target.value))}
                                    className="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm"
                                />
                            </div>
                        </div>
                    </div>

                    <div className="rounded-xl border border-slate-800 bg-slate-900 p-5 space-y-4">
                        <div className="flex items-center justify-between">
                            <div>
                                <h2 className="text-base font-semibold">ASA Gateway Integration</h2>
                                <p className="text-xs text-slate-400">
                                    Forward normalized alerts via HTTP webhook (POST /zabbix)
                                </p>
                            </div>
                            <label className="flex items-center gap-2 text-sm">
                                <input
                                    type="checkbox"
                                    checked={form.data.gateway_enabled}
                                    onChange={(e) => form.setData('gateway_enabled', e.target.checked)}
                                />
                                Enabled
                            </label>
                        </div>

                        <div className="grid sm:grid-cols-2 gap-3">
                            <div>
                                <label className="block text-xs text-slate-400 mb-1">Gateway Base URL</label>
                                <input
                                    type="url"
                                    value={form.data.gateway_url}
                                    onChange={(e) => form.setData('gateway_url', e.target.value)}
                                    placeholder="https://gateway.example.com"
                                    className="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm"
                                />
                            </div>
                            <div>
                                <label className="block text-xs text-slate-400 mb-1">Bearer Token</label>
                                <input
                                    type="password"
                                    value={form.data.gateway_token}
                                    onChange={(e) => form.setData('gateway_token', e.target.value)}
                                    className="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm"
                                />
                            </div>
                            <div className="sm:col-span-2">
                                <label className="block text-xs text-slate-400 mb-1">Event Kinds to Forward</label>
                                <input
                                    type="text"
                                    value={form.data.gateway_kinds}
                                    onChange={(e) => form.setData('gateway_kinds', e.target.value)}
                                    placeholder="critical,login_fail"
                                    className="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm"
                                />
                                <p className="text-[11px] text-slate-500 mt-1">
                                    Comma-separated event kinds (e.g. critical,login_fail or critical,change,login_fail)
                                </p>
                            </div>
                        </div>
                    </div>

                    <div className="rounded-xl border border-slate-800 bg-slate-900 p-5 space-y-4">
                        <h2 className="text-base font-semibold">Notification Timezone</h2>
                        <div className="grid sm:grid-cols-4 gap-3">
                            <div>
                                <label className="block text-xs text-slate-400 mb-1">Primary Label</label>
                                <input
                                    type="text"
                                    value={form.data.primary_tz_label}
                                    onChange={(e) => form.setData('primary_tz_label', e.target.value)}
                                    className="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm"
                                />
                            </div>
                            <div>
                                <label className="block text-xs text-slate-400 mb-1">Primary UTC Offset</label>
                                <input
                                    type="number"
                                    value={form.data.primary_tz_offset_hours}
                                    onChange={(e) => form.setData('primary_tz_offset_hours', Number(e.target.value))}
                                    className="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm"
                                />
                            </div>
                            <div>
                                <label className="block text-xs text-slate-400 mb-1">Secondary Label</label>
                                <input
                                    type="text"
                                    value={form.data.secondary_tz_label}
                                    onChange={(e) => form.setData('secondary_tz_label', e.target.value)}
                                    className="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm"
                                />
                            </div>
                            <div>
                                <label className="block text-xs text-slate-400 mb-1">Secondary UTC Offset</label>
                                <input
                                    type="number"
                                    value={form.data.secondary_tz_offset_hours}
                                    onChange={(e) => form.setData('secondary_tz_offset_hours', Number(e.target.value))}
                                    className="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm"
                                />
                            </div>
                        </div>
                    </div>

                    <button
                        type="submit"
                        disabled={form.processing}
                        className="bg-sky-600 hover:bg-sky-500 text-white text-sm font-medium px-5 py-2.5 rounded-lg cursor-pointer"
                    >
                        Save All Settings
                    </button>
                </form>

                <form
                    onSubmit={handleTestWaha}
                    className="rounded-xl border border-slate-800 bg-slate-900 p-5 flex items-center justify-between"
                >
                    <div>
                        <div className="text-sm font-medium">Test WAHA Delivery</div>
                        <div className="text-xs text-slate-400">Sends a test message to the Config Change group</div>
                    </div>
                    <button
                        type="submit"
                        disabled={testForm.processing}
                        className="bg-emerald-700 hover:bg-emerald-600 text-white text-xs font-medium px-4 py-2 rounded-lg cursor-pointer"
                    >
                        Send Test Message
                    </button>
                </form>

                <form
                    onSubmit={handleTestGateway}
                    className="rounded-xl border border-slate-800 bg-slate-900 p-5 flex items-center justify-between"
                >
                    <div>
                        <div className="text-sm font-medium">Test ASA Gateway Health</div>
                        <div className="text-xs text-slate-400">Calls GET /health on the saved Gateway Base URL</div>
                    </div>
                    <button
                        type="submit"
                        disabled={testGatewayForm.processing}
                        className="bg-emerald-700 hover:bg-emerald-600 text-white text-xs font-medium px-4 py-2 rounded-lg cursor-pointer"
                    >
                        Test Gateway Health
                    </button>
                </form>
            </div>
        </AppLayout>
    );
}
