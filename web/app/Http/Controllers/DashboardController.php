<?php

namespace App\Http\Controllers;

use App\Models\Router;
use App\Models\SyslogEvent;
use Illuminate\Http\Request;

class DashboardController extends Controller
{
    public function index(Request $request)
    {
        $query = SyslogEvent::query()->orderByDesc('occurred_at')->orderByDesc('id');

        if ($kind = $request->string('kind')->toString()) {
            $query->where('kind', $kind);
        }
        if ($router = $request->string('router_ip')->toString()) {
            $query->where('router_ip', $router);
        }
        if ($search = $request->string('q')->toString()) {
            $query->where(function ($q) use ($search) {
                $q->where('title', 'like', "%{$search}%")
                    ->orWhere('affects', 'like', "%{$search}%")
                    ->orWhere('actor', 'like', "%{$search}%")
                    ->orWhere('raw_body', 'like', "%{$search}%");
            });
        }

        $events = $query->paginate(30)->withQueryString();
        $since = now()->subDay();

        $stats = [
            'total_24h' => SyslogEvent::where('occurred_at', '>=', $since)->count(),
            'changes_24h' => SyslogEvent::where('occurred_at', '>=', $since)->where('kind', 'change')->count(),
            'critical_24h' => SyslogEvent::where('occurred_at', '>=', $since)->where('kind', 'critical')->count(),
            'login_fail_24h' => SyslogEvent::where('occurred_at', '>=', $since)->where('kind', 'login_fail')->count(),
            'routers_count' => Router::where('is_active', true)->count(),
        ];

        $routers = Router::orderBy('name')->get();

        return view('dashboard', compact('events', 'stats', 'routers'));
    }

    public function feed(Request $request)
    {
        $query = SyslogEvent::query()->orderByDesc('occurred_at')->orderByDesc('id');
        if ($kind = $request->string('kind')->toString()) {
            $query->where('kind', $kind);
        }
        if ($router = $request->string('router_ip')->toString()) {
            $query->where('router_ip', $router);
        }

        return response()->json([
            'events' => $query->limit(50)->get(),
        ]);
    }
}
