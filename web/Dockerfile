FROM php:8.3-cli-alpine
RUN apk add --no-cache postgresql-dev git unzip \
    && docker-php-ext-install pdo_pgsql
COPY --from=composer:2 /usr/bin/composer /usr/bin/composer
WORKDIR /var/www/html
COPY . .
RUN composer install --no-dev --optimize-autoloader --no-interaction \
    && mkdir -p storage/framework/{cache,sessions,views} storage/logs bootstrap/cache \
    && chmod +x /var/www/html/docker-entrypoint.sh
EXPOSE 8000
ENTRYPOINT ["/var/www/html/docker-entrypoint.sh"]
