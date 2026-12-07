#include "NetworkClientSecure.h"

// Why an encrypted client does not connect, said once for every server it is asked for.
int NetworkClientSecure::refuse(const char *host, uint16_t port) {
    Serial.printf("Kislap: its ESP32 cannot encrypt yet, so nothing is reached at %s, port %u, over TLS (https, wss, mqtts). Use the plain form of the address where the server has one.\n", host ? host : "the server", (unsigned)port);
    return 0;
}

int NetworkClientSecure::connect(IPAddress ip, uint16_t port) {
    return refuse(ip.toString().c_str(), port);
}

int NetworkClientSecure::connect(IPAddress ip, uint16_t port, int32_t) {
    return refuse(ip.toString().c_str(), port);
}

int NetworkClientSecure::connect(const char *host, uint16_t port) {
    return refuse(host, port);
}

int NetworkClientSecure::connect(const char *host, uint16_t port, int32_t) {
    return refuse(host, port);
}

int NetworkClientSecure::connect(IPAddress ip, uint16_t port, const char *, const char *, const char *) {
    return refuse(ip.toString().c_str(), port);
}

int NetworkClientSecure::connect(const char *host, uint16_t port, const char *, const char *, const char *) {
    return refuse(host, port);
}

int NetworkClientSecure::connect(IPAddress ip, uint16_t port, const char *, const char *) {
    return refuse(ip.toString().c_str(), port);
}

int NetworkClientSecure::connect(const char *host, uint16_t port, const char *, const char *) {
    return refuse(host, port);
}

int NetworkClientSecure::lastError(char *buffer, const size_t size) {
    if (buffer && size > 0) {
        strncpy(buffer, "Kislap's ESP32 cannot encrypt yet", size - 1);
        buffer[size - 1] = 0;
    }
    return -1;
}
