<?php

namespace App\Http\Controllers;

use App\Models\Setting;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Http;

class SettingsController extends Controller
{
    public function index()
    {
        $settings = Setting::query()->pluck('value', 'key');

        return view('settings', compact('settings'));
    }

    public function update(Request $request)
    {
        $keys = [
            'waha_url',
            'waha_api_key',
            'waha_session',
            'waha_dedup_seconds',
            'waha_group_critical',
            'waha_group_change',
            'waha_group_login_fail',
            'waha_group_syslog',
            'zabbix_host',
            'zabbix_port',
            'primary_tz_label',
            'primary_tz_offset_hours',
            'secondary_tz_label',
            'secondary_tz_offset_hours',
        ];

        Setting::setValue('waha_enabled', $request->boolean('waha_enabled'));
        Setting::setValue('zabbix_enabled', $request->boolean('zabbix_enabled'));

        foreach ($keys as $key) {
            if ($request->has($key)) {
                Setting::setValue($key, (string) $request->input($key, ''));
            }
        }

        return redirect()->route('settings.index')->with('status', 'Settings saved. Rust ingestor syncs automatically.');
    }

    public function testWaha(Request $request)
    {
        $url = rtrim((string) Setting::getValue('waha_url', ''), '/');
        $chatId = $request->string('chat_id')->toString()
            ?: (string) Setting::getValue('waha_group_change', '');

        if (! $url || ! $chatId) {
            return back()->with('error', 'WAHA URL and target group chat ID are required.');
        }

        $req = Http::timeout(6);
        if ($apiKey = (string) Setting::getValue('waha_api_key', '')) {
            $req = $req->withHeaders(['X-Api-Key' => $apiKey]);
        }

        $resp = $req->post("{$url}/api/sendText", [
            'session' => Setting::getValue('waha_session', 'default'),
            'chatId' => $chatId,
            'text' => "✅ *MikroTik Syslog Hub*\nTest notification from Web Settings.",
        ]);

        if ($resp->successful()) {
            return back()->with('status', 'Test WAHA message sent.');
        }

        return back()->with('error', 'WAHA returned HTTP '.$resp->status());
    }
}
