#include "NetworkUdp.h"

#include "WiFi.h"

// The most a packet carries here: what fits in one frame of a network.
static const size_t PACKET_MOST = 1460;

uint8_t NetworkUDP::begin(IPAddress address, uint16_t port) {
    (void)address;
    return begin(port);
}

uint8_t NetworkUDP::begin(uint16_t port) {
    stop();
    kislap_radio_start();
    long handle = kislap_radio(KISLAP_UDP_OPEN, port, 0, nullptr, 0, nullptr, 0, nullptr);
    handle_ = handle > 0 ? static_cast<int>(handle) : 0;
    return handle_ > 0;
}

uint8_t NetworkUDP::beginMulticast(IPAddress address, uint16_t port) {
    group_ = address;
    group_port_ = port;
    return begin(port);
}

void NetworkUDP::stop() {
    if (handle_ > 0) {
        kislap_radio(KISLAP_UDP_CLOSE, handle_, 0, nullptr, 0, nullptr, 0, nullptr);
        handle_ = 0;
    }
    free(out_);
    out_ = nullptr;
    out_length_ = 0;
    left_ = 0;
}

int NetworkUDP::beginMulticastPacket() {
    return group_port_ ? beginPacket(group_, group_port_) : 0;
}

int NetworkUDP::beginPacket() {
    // An answer: to whoever the packet being read came from.
    return from_port_ ? beginPacket(from_, from_port_) : 0;
}

int NetworkUDP::beginPacket(IPAddress ip, uint16_t port) {
    // A socket that only sends is given a port of its own.
    if (handle_ <= 0 && !begin(static_cast<uint16_t>(0))) {
        return 0;
    }
    if (!out_) {
        out_ = static_cast<uint8_t *>(malloc(6 + PACKET_MOST));
        if (!out_) {
            return 0;
        }
    }
    to_ = ip;
    to_port_ = port;
    out_length_ = 0;
    return 1;
}

int NetworkUDP::beginPacket(const char *host, uint16_t port) {
    IPAddress ip;
    if (!WiFiClass::hostByName(host, ip)) {
        return 0;
    }
    return beginPacket(ip, port);
}

int NetworkUDP::endPacket() {
    if (handle_ <= 0 || !out_) {
        return 0;
    }
    for (int i = 0; i < 4; ++i) {
        out_[i] = to_[i];
    }
    out_[4] = static_cast<uint8_t>(to_port_);
    out_[5] = static_cast<uint8_t>(to_port_ >> 8);
    long sent = kislap_radio(KISLAP_UDP_SEND, handle_, 0, out_, 6 + out_length_, nullptr, 0, nullptr);
    out_length_ = 0;
    return sent >= 0;
}

size_t NetworkUDP::write(uint8_t byte) {
    return write(&byte, 1);
}

size_t NetworkUDP::write(const uint8_t *buffer, size_t size) {
    if (!out_ || !buffer) {
        return 0;
    }
    size_t room = PACKET_MOST - out_length_;
    if (size > room) {
        size = room;
    }
    memcpy(out_ + 6 + out_length_, buffer, size);
    out_length_ += size;
    return size;
}

int NetworkUDP::parsePacket() {
    left_ = 0;
    if (handle_ <= 0) {
        return 0;
    }
    uint8_t who[6] = {0, 0, 0, 0, 0, 0};
    long length = kislap_radio(KISLAP_UDP_NEXT, handle_, 0, nullptr, 0, who, 6, nullptr);
    if (length <= 0) {
        return 0;
    }
    from_ = IPAddress(who[0], who[1], who[2], who[3]);
    from_port_ = static_cast<uint16_t>(who[4] | who[5] << 8);
    left_ = static_cast<int>(length);
    return left_;
}

int NetworkUDP::read() {
    unsigned char byte;
    return read(&byte, 1) == 1 ? byte : -1;
}

int NetworkUDP::read(unsigned char *buffer, size_t len) {
    if (handle_ <= 0 || left_ <= 0 || !buffer || !len) {
        return left_ > 0 ? 0 : -1;
    }
    long got = 0;
    kislap_radio(KISLAP_UDP_READ, handle_, 0, nullptr, 0, buffer, len, &got);
    if (got <= 0) {
        left_ = 0;
        return -1;
    }
    left_ -= static_cast<int>(got);
    return static_cast<int>(got);
}

int NetworkUDP::peek() {
    if (handle_ <= 0 || left_ <= 0) {
        return -1;
    }
    unsigned char byte;
    long got = 0;
    kislap_radio(KISLAP_UDP_READ, handle_, 1, nullptr, 0, &byte, 1, &got);
    return got == 1 ? byte : -1;
}

void NetworkUDP::clear() {
    unsigned char bytes[64];
    while (left_ > 0 && read(bytes, sizeof bytes) > 0) {
    }
    left_ = 0;
}
