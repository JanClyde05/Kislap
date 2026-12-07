#include "NetworkClient.h"

// The stream as the copies of a client share it. It is closed when the last copy lets go,
// or at once when one of them says stop().
struct KislapStream {
    int handle;
    int holders;
    // Bytes that were fetched from the chip and not yet handed to the sketch.
    uint16_t have;
    uint16_t at;
    uint8_t ahead[512];
};

static void close_stream(KislapStream *stream) {
    if (stream->handle > 0) {
        kislap_radio(KISLAP_TCP_CLOSE, stream->handle, 0, nullptr, 0, nullptr, 0, nullptr);
        stream->handle = 0;
    }
    stream->have = 0;
    stream->at = 0;
}

// Fetches what has come, when nothing is left of what was fetched before.
static bool fill(KislapStream *stream) {
    if (stream->at < stream->have) {
        return true;
    }
    stream->at = 0;
    stream->have = 0;
    if (stream->handle <= 0) {
        return false;
    }
    long got = 0;
    kislap_radio(KISLAP_TCP_READ, stream->handle, 0, nullptr, 0, stream->ahead, sizeof stream->ahead, &got);
    if (got > 0) {
        stream->have = static_cast<uint16_t>(got);
    }
    return stream->have > 0;
}

NetworkClient::NetworkClient() {}

NetworkClient::NetworkClient(int handle) {
    if (handle > 0) {
        KislapStream *made = static_cast<KislapStream *>(calloc(1, sizeof(KislapStream)));
        if (made) {
            made->handle = handle;
            take(made);
        } else {
            kislap_radio(KISLAP_TCP_CLOSE, handle, 0, nullptr, 0, nullptr, 0, nullptr);
        }
    }
}

NetworkClient::NetworkClient(const NetworkClient &other) : ESPLwIPClient(other), connect_timeout_(other.connect_timeout_) {
    take(other.stream_);
}

NetworkClient::NetworkClient(NetworkClient &&other) noexcept : connect_timeout_(other.connect_timeout_) {
    stream_ = other.stream_;
    other.stream_ = nullptr;
    setTimeout(other.getTimeout());
}

NetworkClient &NetworkClient::operator=(const NetworkClient &other) {
    if (this != &other && stream_ != other.stream_) {
        let_go();
        take(other.stream_);
    }
    connect_timeout_ = other.connect_timeout_;
    return *this;
}

NetworkClient &NetworkClient::operator=(NetworkClient &&other) noexcept {
    if (this != &other) {
        let_go();
        stream_ = other.stream_;
        other.stream_ = nullptr;
        connect_timeout_ = other.connect_timeout_;
    }
    return *this;
}

NetworkClient::~NetworkClient() {
    let_go();
}

void NetworkClient::take(KislapStream *stream) {
    stream_ = stream;
    if (stream_) {
        ++stream_->holders;
    }
}

void NetworkClient::let_go() {
    if (stream_ && --stream_->holders <= 0) {
        close_stream(stream_);
        free(stream_);
    }
    stream_ = nullptr;
}

int NetworkClient::open(const void *who, size_t length, uint16_t port, int32_t timeout) {
    let_go();
    kislap_radio_start();
    if (timeout <= 0) {
        timeout = static_cast<int32_t>(connect_timeout_);
    }
    long handle = kislap_radio(KISLAP_TCP_CONNECT, port, timeout, who, length, nullptr, 0, nullptr);
    if (handle <= 0) {
        return 0;
    }
    KislapStream *made = static_cast<KislapStream *>(calloc(1, sizeof(KislapStream)));
    if (!made) {
        kislap_radio(KISLAP_TCP_CLOSE, handle, 0, nullptr, 0, nullptr, 0, nullptr);
        return 0;
    }
    made->handle = static_cast<int>(handle);
    take(made);
    return 1;
}

int NetworkClient::connect(IPAddress ip, uint16_t port) {
    return connect(ip, port, static_cast<int32_t>(connect_timeout_));
}

int NetworkClient::connect(IPAddress ip, uint16_t port, int32_t timeout_ms) {
    uint8_t bytes[4] = {ip[0], ip[1], ip[2], ip[3]};
    return open(bytes, 4, port, timeout_ms);
}

int NetworkClient::connect(const char *host, uint16_t port) {
    return connect(host, port, static_cast<int32_t>(connect_timeout_));
}

int NetworkClient::connect(const char *host, uint16_t port, int32_t timeout_ms) {
    if (!host || !*host) {
        return 0;
    }
    return open(host, strlen(host) + 1, port, timeout_ms);
}

size_t NetworkClient::write(uint8_t data) {
    return write(&data, 1);
}

size_t NetworkClient::write(const uint8_t *buf, size_t size) {
    if (!stream_ || stream_->handle <= 0 || !buf) {
        return 0;
    }
    size_t sent = 0;
    unsigned long began = millis();
    while (sent < size) {
        size_t piece = size - sent > 8192 ? 8192 : size - sent;
        long wrote = kislap_radio(KISLAP_TCP_WRITE, stream_->handle, 0, buf + sent, piece, nullptr, 0, nullptr);
        if (wrote < 0) {
            // The other end is gone.
            close_stream(stream_);
            setWriteError();
            break;
        }
        sent += static_cast<size_t>(wrote);
        if (static_cast<size_t>(wrote) < piece) {
            // The other end has not read what it was sent: it is given a moment.
            if (millis() - began > 5000) {
                break;
            }
            delay(2);
        }
    }
    return sent;
}

size_t NetworkClient::write(Stream &stream) {
    uint8_t bytes[256];
    size_t total = 0;
    while (stream.available() > 0) {
        size_t got = stream.readBytes(bytes, sizeof bytes);
        if (!got) {
            break;
        }
        size_t wrote = write(bytes, got);
        total += wrote;
        if (wrote < got) {
            break;
        }
    }
    return total;
}

int NetworkClient::available() {
    if (!stream_) {
        return 0;
    }
    int kept = stream_->have - stream_->at;
    if (stream_->handle <= 0) {
        return kept;
    }
    long waiting = kislap_radio(KISLAP_TCP_AVAILABLE, stream_->handle, 0, nullptr, 0, nullptr, 0, nullptr);
    return kept + (waiting > 0 ? static_cast<int>(waiting) : 0);
}

int NetworkClient::read() {
    if (!stream_ || !fill(stream_)) {
        return -1;
    }
    return stream_->ahead[stream_->at++];
}

int NetworkClient::read(uint8_t *buf, size_t size) {
    if (!stream_ || !buf || !size) {
        return -1;
    }
    size_t got = 0;
    while (got < size && fill(stream_)) {
        size_t piece = static_cast<size_t>(stream_->have - stream_->at);
        if (piece > size - got) {
            piece = size - got;
        }
        memcpy(buf + got, stream_->ahead + stream_->at, piece);
        stream_->at += static_cast<uint16_t>(piece);
        got += piece;
    }
    return got ? static_cast<int>(got) : -1;
}

size_t NetworkClient::readBytes(char *buffer, size_t length) {
    size_t got = 0;
    unsigned long began = millis();
    while (got < length) {
        int piece = read(reinterpret_cast<uint8_t *>(buffer) + got, length - got);
        if (piece > 0) {
            got += static_cast<size_t>(piece);
            began = millis();
            continue;
        }
        if (!connected() || millis() - began >= getTimeout()) {
            break;
        }
        delay(1);
    }
    return got;
}

int NetworkClient::peek() {
    if (!stream_ || !fill(stream_)) {
        return -1;
    }
    return stream_->ahead[stream_->at];
}

void NetworkClient::clear() {
    while (stream_ && fill(stream_)) {
        stream_->at = stream_->have;
    }
}

void NetworkClient::stop() {
    if (stream_) {
        close_stream(stream_);
    }
    let_go();
}

uint8_t NetworkClient::connected() {
    if (!stream_) {
        return 0;
    }
    if (stream_->at < stream_->have) {
        return 1;
    }
    if (stream_->handle <= 0) {
        return 0;
    }
    return kislap_radio(KISLAP_TCP_STATE, stream_->handle, 0, nullptr, 0, nullptr, 0, nullptr) == 1;
}

int NetworkClient::fd() const {
    return stream_ && stream_->handle > 0 ? stream_->handle : -1;
}

static void peer(const KislapStream *stream, long which, IPAddress &ip, uint16_t &port) {
    uint8_t bytes[6] = {0, 0, 0, 0, 0, 0};
    if (stream && stream->handle > 0) {
        kislap_radio(KISLAP_TCP_PEER, stream->handle, which, nullptr, 0, bytes, 6, nullptr);
    }
    ip = IPAddress(bytes[0], bytes[1], bytes[2], bytes[3]);
    port = static_cast<uint16_t>(bytes[4] | bytes[5] << 8);
}

IPAddress NetworkClient::remoteIP() const {
    IPAddress ip;
    uint16_t port;
    peer(stream_, 0, ip, port);
    return ip;
}

uint16_t NetworkClient::remotePort() const {
    IPAddress ip;
    uint16_t port;
    peer(stream_, 0, ip, port);
    return port;
}

IPAddress NetworkClient::localIP() const {
    IPAddress ip;
    uint16_t port;
    peer(stream_, 1, ip, port);
    return ip;
}

uint16_t NetworkClient::localPort() const {
    IPAddress ip;
    uint16_t port;
    peer(stream_, 1, ip, port);
    return port;
}
