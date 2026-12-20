<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration {
    public function up(): void
    {
        Schema::create('syslog_events', function (Blueprint $table) {
            $table->id();
            $table->string('router_ip')->index();
            $table->string('router_name')->index();
            $table->string('kind', 32)->index();
            $table->string('severity', 24)->default('info');
            $table->string('topic', 64)->default('system,info');
            $table->string('actor')->nullable();
            $table->string('actor_ip')->nullable();
            $table->string('actor_proto', 32)->nullable();
            $table->string('title');
            $table->string('command_head')->nullable();
            $table->string('menu')->nullable();
            $table->string('action', 32)->nullable();
            $table->text('impact')->nullable();
            $table->text('affects')->nullable();
            $table->json('changed_json')->nullable();
            $table->json('params_json')->nullable();
            $table->text('raw_body');
            $table->text('whatsapp_message')->nullable();
            $table->timestamp('occurred_at')->index();
            $table->timestamps();
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('syslog_events');
    }
};
