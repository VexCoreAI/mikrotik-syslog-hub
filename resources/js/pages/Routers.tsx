import { Head, router, useForm } from '@inertiajs/react';
import AppLayout from '../layouts/AppLayout';

interface RouterItem {
    id: number;
    ip_address: string;
    name: string;
    zabbix_host: string | null;
    is_active: boolean;
    notes: string | null;
}

interface RoutersProps {
    routers: RouterItem[];
}

function RouterRow({ item }: { item: RouterItem }) {
    const form = useForm({
        name: item.name,
        zabbix_host: item.zabbix_host ?? '',
        is_active: item.is_active,
    });

    const handleUpdate = (e: React.FormEvent) => {
        e.preventDefault();
        form.put(`/routers/${item.id}`);
    };

    const handleDelete = () => {
        router.delete(`/routers/${item.id}`);
    };

    return (
        <form onSubmit={handleUpdate} className="p-4 flex flex-wrap items-center gap-3">
            <div className="w-36 font-mono text-xs text-sky-300">{item.ip_address}</div>
            <input
                type="text"
                value={form.data.name}
                onChange={(e) => form.setData('name', e.target.value)}
                className="bg-slate-950 border border-slate-700 rounded px-2.5 py-1 text-sm flex-1 min-w-[140px]"
            />
            <input
                type="text"
                value={form.data.zabbix_host}
                onChange={(e) => form.setData('zabbix_host', e.target.value)}
                placeholder="Zabbix host"
                className="bg-slate-950 border border-slate-700 rounded px-2.5 py-1 text-sm w-40"
            />
            <label className="flex items-center gap-1.5 text-xs text-slate-300">
                <input
                    type="checkbox"
                    checked={form.data.is_active}
                    onChange={(e) => form.setData('is_active', e.target.checked)}
                />
                Active
            </label>
            <button
                type="submit"
                disabled={form.processing}
                className="text-xs bg-slate-800 hover:bg-slate-700 px-3 py-1.5 rounded cursor-pointer"
            >
                Update
            </button>
            <button
                type="button"
                onClick={handleDelete}
                className="text-xs text-rose-400 hover:text-rose-300 px-2 py-1.5 cursor-pointer"
            >
                Delete
            </button>
        </form>
    );
}

export default function Routers({ routers }: RoutersProps) {
    const createForm = useForm({
        ip_address: '',
        name: '',
        zabbix_host: '',
        is_active: true,
    });

    const handleCreate = (e: React.FormEvent) => {
        e.preventDefault();
        createForm.post('/routers', {
            onSuccess: () => createForm.reset(),
        });
    };

    return (
        <AppLayout>
            <Head title="Routers · MikroTik Syslog Hub" />

            <div className="grid md:grid-cols-3 gap-6">
                <div className="rounded-xl border border-slate-800 bg-slate-900 p-5 h-fit">
                    <h2 className="text-base font-semibold mb-4">Add Router</h2>
                    <form onSubmit={handleCreate} className="space-y-3">
                        <div>
                            <label className="block text-xs text-slate-400 mb-1">Router IP</label>
                            <input
                                type="text"
                                required
                                value={createForm.data.ip_address}
                                onChange={(e) => createForm.setData('ip_address', e.target.value)}
                                placeholder="192.0.2.1"
                                className="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm"
                            />
                            {createForm.errors.ip_address && (
                                <p className="text-xs text-rose-400 mt-1">{createForm.errors.ip_address}</p>
                            )}
                        </div>
                        <div>
                            <label className="block text-xs text-slate-400 mb-1">Display Name</label>
                            <input
                                type="text"
                                required
                                value={createForm.data.name}
                                onChange={(e) => createForm.setData('name', e.target.value)}
                                placeholder="Core Router"
                                className="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm"
                            />
                            {createForm.errors.name && (
                                <p className="text-xs text-rose-400 mt-1">{createForm.errors.name}</p>
                            )}
                        </div>
                        <div>
                            <label className="block text-xs text-slate-400 mb-1">Zabbix Host (optional)</label>
                            <input
                                type="text"
                                value={createForm.data.zabbix_host}
                                onChange={(e) => createForm.setData('zabbix_host', e.target.value)}
                                placeholder="RTR-CORE-01"
                                className="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm"
                            />
                        </div>
                        <label className="flex items-center gap-2 text-xs text-slate-300">
                            <input
                                type="checkbox"
                                checked={createForm.data.is_active}
                                onChange={(e) => createForm.setData('is_active', e.target.checked)}
                                className="rounded bg-slate-800 border-slate-600"
                            />
                            Active
                        </label>
                        <button
                            type="submit"
                            disabled={createForm.processing}
                            className="w-full bg-sky-600 hover:bg-sky-500 text-white text-sm font-medium py-2 rounded-lg cursor-pointer"
                        >
                            Save Router
                        </button>
                    </form>
                </div>

                <div className="md:col-span-2 rounded-xl border border-slate-800 bg-slate-900 overflow-hidden">
                    <div className="px-5 py-4 border-b border-slate-800 flex items-center justify-between">
                        <h2 className="text-base font-semibold">Registered Routers</h2>
                        <span className="text-xs text-slate-400">Unknown IPs are auto-discovered on first syslog</span>
                    </div>
                    <div className="divide-y divide-slate-800">
                        {routers.length === 0 ? (
                            <div className="p-8 text-center text-sm text-slate-500">No routers registered yet.</div>
                        ) : (
                            routers.map((r) => <RouterRow key={r.id} item={r} />)
                        )}
                    </div>
                </div>
            </div>
        </AppLayout>
    );
}
