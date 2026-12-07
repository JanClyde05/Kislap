#include "NetworkServer.h"

void NetworkServer::begin(uint16_t port) {
    if (port) {
        if (handle_ > 0 && port != port_) {
            end();
        }
        port_ = port;
    }
    if (handle_ > 0) {
        return;
    }
    kislap_radio_start();
    long handle = kislap_radio(KISLAP_TCP_LISTEN, port_, 0, nullptr, 0, nullptr, 0, nullptr);
    handle_ = handle > 0 ? static_cast<int>(handle) : 0;
}

NetworkClient NetworkServer::accept() {
    if (handle_ <= 0) {
        return NetworkClient();
    }
    long came = kislap_radio(KISLAP_TCP_ACCEPT, handle_, 0, nullptr, 0, nullptr, 0, nullptr);
    return came > 0 ? NetworkClient(static_cast<int>(came)) : NetworkClient();
}

bool NetworkServer::hasClient() {
    return handle_ > 0 && kislap_radio(KISLAP_TCP_ACCEPT, handle_, 1, nullptr, 0, nullptr, 0, nullptr) == 1;
}

void NetworkServer::end() {
    if (handle_ > 0) {
        kislap_radio(KISLAP_TCP_CLOSE, handle_, 0, nullptr, 0, nullptr, 0, nullptr);
        handle_ = 0;
    }
}
