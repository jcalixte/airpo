FROM eclipse-mosquitto:2.0

COPY mosquitto.conf acl /mosquitto/config/
COPY entrypoint.sh /usr/local/bin/airpo-entrypoint.sh
RUN chmod 0755 /usr/local/bin/airpo-entrypoint.sh \
 && chown mosquitto:mosquitto /mosquitto/config/acl \
 && chmod 0600 /mosquitto/config/acl

ENTRYPOINT ["/usr/local/bin/airpo-entrypoint.sh"]
