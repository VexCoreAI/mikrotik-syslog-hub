<?php

namespace App\Http\Controllers;

use App\Models\Router;
use App\Models\Setting;
use App\Models\SyslogEvent;
use Illuminate\Http\Request;

class InternalApiController extends Controller
{
    private function authorizeIngestor(Request $request): void
    {
        $expected = (string) config('app.ingest_token');
        $provided = (string) $request->header('X-Ingest-Token', '');
        abort_unless($expected !== '' && hash_equals($expected, $provided), 401, 'Unauthorized ingest token');
    }

    public function config(Request $request)
    {
        $this->authorizeIngestor($request);

        return response()->json(Setting::asIngestorConfig());
    }

    public function storeEvent(Request $request)
    {
        $this->authorizeIngestor($request);

        $data = $request->validate([
            'router_ip' => ['required', 'string', 'max:64'],
            'router_name' => ['required', 'string', 'max:120'],
            'kind' => ['required', 'string', 'max:32'],
            'severity' => ['required', 'string', 'max:24'],
            'topic' => ['required', 'string', 'max:64'],
            'actor' => ['nullable', 'string', 'max:120'],
            'actor_ip' => ['nullable', 'string', 'max:64'],
            'actor_proto' => ['nullable', 'string', 'max:32'],
            'title' => ['required', 'string', 'max:255'],
            'command_head' => ['nullable', 'string', 'max:255'],
            'menu' => ['nullable', 'string', 'max:120'],
            'action' => ['nullable', 'string', 'max:32'],
            'impact' => ['nullable', 'string'],
            'affects' => ['nullable', 'string'],
            'changed' => ['nullable', 'array'],
            'params' => ['nullable', 'array'],
            'raw_body' => ['required', 'string'],
            'whatsapp_message' => ['nullable', 'string'],
            'occurred_at' => ['required', 'date'],
        ]);

        // Auto-discover new router IPs so they appear in Web UI immediately
        Router::firstOrCreate(
            ['ip_address' => $data['router_ip']],
            ['name' => $data['router_name'], 'is_active' => true]
        );

        $event = SyslogEvent::create([
            'router_ip' => $data['router_ip'],
            'router_name' => $data['router_name'],
            'kind' => $data['kind'],
            'severity' => $data['severity'],
            'topic' => $data['topic'],
            'actor' => $data['actor'] ?? null,
            'actor_ip' => $data['actor_ip'] ?? null,
            'actor_proto' => $data['actor_proto'] ?? null,
            'title' => $data['title'],
            'command_head' => $data['command_head'] ?? null,
            'menu' => $data['menu'] ?? null,
            'action' => $data['action'] ?? null,
            'impact' => $data['impact'] ?? null,
            'affects' => $data['affects'] ?? null,
            'changed_json' => $data['changed'] ?? [],
            'params_json' => $data['params'] ?? [],
            'raw_body' => $data['raw_body'],
            'whatsapp_message' => $data['whatsapp_message'] ?? null,
            'occurred_at' => $data['occurred_at'],
        ]);

        return response()->json(['id' => $event->id], 201);
    }
}
