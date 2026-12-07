#include "HTTPClient.h"

static const char BASE64[] = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

// A text as base64, for the header that carries a name and a password.
static String base64(const String &text) {
    String out;
    const uint8_t *bytes = reinterpret_cast<const uint8_t *>(text.c_str());
    size_t length = text.length();
    for (size_t at = 0; at < length; at += 3) {
        uint32_t word = static_cast<uint32_t>(bytes[at]) << 16;
        if (at + 1 < length) {
            word |= static_cast<uint32_t>(bytes[at + 1]) << 8;
        }
        if (at + 2 < length) {
            word |= bytes[at + 2];
        }
        out += BASE64[(word >> 18) & 63];
        out += BASE64[(word >> 12) & 63];
        out += at + 1 < length ? BASE64[(word >> 6) & 63] : '=';
        out += at + 2 < length ? BASE64[word & 63] : '=';
    }
    return out;
}

HTTPClient::HTTPClient() {}

// A client the sketch gave is the sketch's own: it may be gone by now, and is not touched.
// The client this one made for itself closes with it.
HTTPClient::~HTTPClient() {}

// Takes an address of the web apart: http://host:port/path.
bool HTTPClient::parse(const String &url) {
    int scheme = url.indexOf("://");
    if (scheme < 0) {
        log_e("failed to parse protocol");
        return false;
    }
    String protocol = url.substring(0, scheme);
    protocol.toLowerCase();
    if (protocol == "https") {
        Serial.println("Kislap: its ESP32 cannot do https yet. Use an address that begins with http://, or a server that answers both.");
        return false;
    }
    if (protocol != "http") {
        return false;
    }
    String rest = url.substring(scheme + 3);
    int slash = rest.indexOf('/');
    String host = slash < 0 ? rest : rest.substring(0, slash);
    uri_ = slash < 0 ? String("/") : rest.substring(slash);
    // A name and a password before the host: they go into the header that says who asks.
    int at = host.indexOf('@');
    if (at >= 0) {
        authorization_ = base64(host.substring(0, at));
        host = host.substring(at + 1);
    }
    int colon = host.indexOf(':');
    if (colon >= 0) {
        port_ = static_cast<uint16_t>(host.substring(colon + 1).toInt());
        host_ = host.substring(0, colon);
    } else {
        port_ = 80;
        host_ = host;
    }
    return host_.length() > 0;
}

bool HTTPClient::begin(NetworkClient &client, String url) {
    end();
    client_ = &client;
    begun_ = parse(url);
    return begun_;
}

bool HTTPClient::begin(NetworkClient &client, String host, uint16_t port, String uri, bool https) {
    end();
    if (https) {
        Serial.println("Kislap: its ESP32 cannot do https yet.");
        return false;
    }
    client_ = &client;
    host_ = host;
    port_ = port;
    uri_ = uri;
    begun_ = true;
    return true;
}

bool HTTPClient::begin(String url) {
    end();
    client_ = &own_;
    begun_ = parse(url);
    return begun_;
}

bool HTTPClient::begin(String host, uint16_t port, String uri) {
    return begin(own_, host, port, uri, false);
}

bool HTTPClient::begin(String url, const char *CAcert) {
    (void)CAcert;
    return begin(url);
}

bool HTTPClient::begin(String host, uint16_t port, String uri, const char *CAcert) {
    (void)CAcert;
    Serial.println("Kislap: its ESP32 cannot do https yet.");
    (void)host;
    (void)port;
    (void)uri;
    return false;
}

bool HTTPClient::setURL(const String &url) {
    if (url.length() && url[0] == '/') {
        uri_ = url;
        return true;
    }
    String host = host_;
    uint16_t port = port_;
    if (!parse(url)) {
        return false;
    }
    if (host != host_ || port != port_) {
        // Another server: the stream to the first is of no use.
        if (client_) {
            client_->stop();
        }
    }
    return true;
}

void HTTPClient::end() {
    if (client_) {
        // A stream that can be used again is kept; what was not read of the answer is let go.
        if (reuse_ && can_reuse_ && client_->connected() && client_ == &own_) {
            client_->clear();
        } else {
            client_->stop();
        }
    }
    if (client_ != &own_) {
        client_ = nullptr;
    }
    headers_ = "";
    code_ = 0;
    size_ = -1;
    encoding_ = HTTPC_TE_IDENTITY;
    location_ = "";
    begun_ = false;
    for (auto &one : wanted_) {
        one.value = "";
    }
}

bool HTTPClient::connected() {
    return client_ && (client_->connected() || client_->available() > 0);
}

void HTTPClient::setAuthorization(const char *user, const char *password) {
    if (user && password) {
        authorization_ = base64(String(user) + ":" + password);
        authorization_type_ = "Basic";
    }
}

void HTTPClient::setAuthorization(const char *auth) {
    if (auth) {
        authorization_ = auth;
    }
}

void HTTPClient::setAuthorizationType(const char *type) {
    if (type) {
        authorization_type_ = type;
    }
}

void HTTPClient::addHeader(const String &name, const String &value, bool first, bool replace) {
    // The headers the client writes itself are not to be given twice.
    if (name.equalsIgnoreCase("Connection") || name.equalsIgnoreCase("User-Agent") || name.equalsIgnoreCase("Host") || name.equalsIgnoreCase("Content-Length")) {
        return;
    }
    String line = name + ": " + value + "\r\n";
    if (replace) {
        String lower = headers_;
        lower.toLowerCase();
        String key = name + ": ";
        key.toLowerCase();
        int at = lower.startsWith(key) ? 0 : lower.indexOf(String("\n") + key);
        if (at >= 0) {
            int from = at == 0 ? 0 : at + 1;
            int to = headers_.indexOf('\n', from);
            headers_.remove(from, (to < 0 ? headers_.length() : to + 1) - from);
        }
    }
    if (first) {
        headers_ = line + headers_;
    } else {
        headers_ += line;
    }
}

void HTTPClient::collectHeaders(const char *headerKeys[], const size_t headerKeysCount) {
    wanted_.clear();
    for (size_t i = 0; i < headerKeysCount; ++i) {
        wanted_.push_back({String(headerKeys[i]), String()});
    }
}

String HTTPClient::header(const char *name) {
    for (auto &one : wanted_) {
        if (one.key.equalsIgnoreCase(name)) {
            return one.value;
        }
    }
    return String();
}

String HTTPClient::header(size_t i) {
    return i < wanted_.size() ? wanted_[i].value : String();
}

String HTTPClient::headerName(size_t i) {
    return i < wanted_.size() ? wanted_[i].key : String();
}

int HTTPClient::headers() {
    return static_cast<int>(wanted_.size());
}

bool HTTPClient::hasHeader(const char *name) {
    for (auto &one : wanted_) {
        if (one.key.equalsIgnoreCase(name) && one.value.length() > 0) {
            return true;
        }
    }
    return false;
}

bool HTTPClient::connect() {
    if (!client_) {
        return false;
    }
    if (client_->connected()) {
        // What is left of an answer before is not this one's.
        client_->clear();
        return true;
    }
    client_->setTimeout(timeout_);
    return client_->connect(host_.c_str(), port_, connect_timeout_) == 1;
}

bool HTTPClient::send_header(const char *type, size_t length) {
    String head = String(type) + " " + (uri_.length() ? uri_ : String("/")) + (http10_ ? " HTTP/1.0\r\n" : " HTTP/1.1\r\n");
    head += "Host: " + host_;
    if (port_ != 80) {
        head += ":" + String(port_);
    }
    head += "\r\nUser-Agent: " + user_agent_ + "\r\n";
    head += reuse_ && !http10_ ? "Connection: keep-alive\r\n" : "Connection: close\r\n";
    if (!http10_) {
        head += "Accept-Encoding: identity;q=1,chunked;q=0.1,*;q=0\r\n";
    }
    if (authorization_.length()) {
        head += "Authorization: " + authorization_type_ + " " + authorization_ + "\r\n";
    }
    bool carries = strcmp(type, "GET") != 0 && strcmp(type, "HEAD") != 0;
    if (length > 0 || carries) {
        head += "Content-Length: " + String(static_cast<unsigned long>(length)) + "\r\n";
    }
    head += headers_ + "\r\n";
    return client_->write(reinterpret_cast<const uint8_t *>(head.c_str()), head.length()) == head.length();
}

// One line of the answer, without its end. False when the server said nothing in time.
bool HTTPClient::line(String &into) {
    into = "";
    unsigned long began = millis();
    for (;;) {
        int c = client_->read();
        if (c < 0) {
            if (!client_->connected() || millis() - began > timeout_) {
                return into.length() > 0;
            }
            delay(1);
            continue;
        }
        if (c == '\n') {
            return true;
        }
        if (c != '\r') {
            into += static_cast<char>(c);
        }
    }
}

int HTTPClient::read_header() {
    code_ = -1;
    size_ = -1;
    encoding_ = HTTPC_TE_IDENTITY;
    location_ = "";
    can_reuse_ = reuse_ && !http10_;
    String text;
    bool first = true;
    for (;;) {
        if (!line(text)) {
            return fail(first ? HTTPC_ERROR_READ_TIMEOUT : HTTPC_ERROR_CONNECTION_LOST);
        }
        if (first) {
            // "HTTP/1.1 200 OK"
            if (!text.startsWith("HTTP/1.")) {
                return fail(HTTPC_ERROR_NO_HTTP_SERVER);
            }
            if (text.length() > 7 && text[7] == '0') {
                can_reuse_ = false;
            }
            int space = text.indexOf(' ');
            code_ = space < 0 ? -1 : static_cast<int>(text.substring(space + 1).toInt());
            first = false;
            continue;
        }
        if (text.length() == 0) {
            break;
        }
        int colon = text.indexOf(':');
        if (colon < 0) {
            continue;
        }
        String name = text.substring(0, colon);
        String value = text.substring(colon + 1);
        value.trim();
        if (name.equalsIgnoreCase("Content-Length")) {
            size_ = static_cast<int>(value.toInt());
        } else if (name.equalsIgnoreCase("Connection")) {
            if (value.indexOf("close") >= 0) {
                can_reuse_ = false;
            }
        } else if (name.equalsIgnoreCase("Transfer-Encoding")) {
            String lower = value;
            lower.toLowerCase();
            if (lower.indexOf("chunked") >= 0) {
                encoding_ = HTTPC_TE_CHUNKED;
            } else if (lower != "identity") {
                return fail(HTTPC_ERROR_ENCODING);
            }
        } else if (name.equalsIgnoreCase("Location")) {
            location_ = value;
        }
        bool kept = false;
        for (auto &one : wanted_) {
            if (one.key.equalsIgnoreCase(name)) {
                one.value = one.value.length() ? one.value + "," + value : value;
                kept = true;
            }
        }
        if (!kept && collect_all_) {
            wanted_.push_back({name, value});
        }
    }
    if (code_ <= 0) {
        return fail(HTTPC_ERROR_NO_HTTP_SERVER);
    }
    return code_;
}

int HTTPClient::fail(int error) {
    if (client_) {
        client_->stop();
    }
    code_ = error;
    return error;
}

int HTTPClient::GET() {
    return sendRequest("GET");
}

int HTTPClient::POST(uint8_t *payload, size_t size) {
    return sendRequest("POST", payload, size);
}

int HTTPClient::POST(String payload) {
    return POST(reinterpret_cast<uint8_t *>(payload.begin()), payload.length());
}

int HTTPClient::PUT(uint8_t *payload, size_t size) {
    return sendRequest("PUT", payload, size);
}

int HTTPClient::PUT(String payload) {
    return PUT(reinterpret_cast<uint8_t *>(payload.begin()), payload.length());
}

int HTTPClient::PATCH(uint8_t *payload, size_t size) {
    return sendRequest("PATCH", payload, size);
}

int HTTPClient::PATCH(String payload) {
    return PATCH(reinterpret_cast<uint8_t *>(payload.begin()), payload.length());
}

int HTTPClient::sendRequest(const char *type, String payload) {
    return sendRequest(type, reinterpret_cast<uint8_t *>(payload.begin()), payload.length());
}

int HTTPClient::sendRequest(const char *type, uint8_t *payload, size_t size) {
    if (!begun_ || !client_) {
        return fail(HTTPC_ERROR_NOT_CONNECTED);
    }
    for (auto &one : wanted_) {
        one.value = "";
    }
    uint16_t hops = 0;
    for (;;) {
        if (!connect()) {
            return fail(HTTPC_ERROR_CONNECTION_REFUSED);
        }
        if (!send_header(type, payload ? size : 0)) {
            return fail(HTTPC_ERROR_SEND_HEADER_FAILED);
        }
        if (payload && size > 0 && client_->write(payload, size) != size) {
            return fail(HTTPC_ERROR_SEND_PAYLOAD_FAILED);
        }
        int code = read_header();
        // A page that has moved is followed, when the sketch asked for that.
        bool moved = code == 301 || code == 302 || code == 303 || code == 307 || code == 308;
        bool safe = strcmp(type, "GET") == 0 || strcmp(type, "HEAD") == 0;
        if (moved && location_.length() && hops < redirect_limit_ && (follow_ == HTTPC_FORCE_FOLLOW_REDIRECTS || (follow_ == HTTPC_STRICT_FOLLOW_REDIRECTS && safe))) {
            ++hops;
            String to = location_;
            client_->stop();
            if (!setURL(to)) {
                return code;
            }
            if (code == 303) {
                type = "GET";
                payload = nullptr;
                size = 0;
            }
            continue;
        }
        return code;
    }
}

int HTTPClient::sendRequest(const char *type, Stream *stream, size_t size) {
    if (!stream) {
        return fail(HTTPC_ERROR_NO_STREAM);
    }
    // What the stream holds is read whole first: the length has to be said before it.
    uint8_t *all = static_cast<uint8_t *>(malloc(size ? size : 1));
    if (!all) {
        return fail(HTTPC_ERROR_TOO_LESS_RAM);
    }
    size_t got = stream->readBytes(all, size);
    int code = sendRequest(type, all, got);
    free(all);
    return code;
}

NetworkClient &HTTPClient::getStream(void) {
    return client_ ? *client_ : own_;
}

NetworkClient *HTTPClient::getStreamPtr(void) {
    return client_;
}

// Reads so many bytes of the answer to a stream or to a text. Returns how many came.
int HTTPClient::piece(Stream *to, String *text, int length) {
    uint8_t bytes[256];
    int got = 0;
    unsigned long began = millis();
    while (length < 0 || got < length) {
        size_t want = sizeof bytes;
        if (length >= 0 && static_cast<size_t>(length - got) < want) {
            want = static_cast<size_t>(length - got);
        }
        int count = client_->read(bytes, want);
        if (count > 0) {
            if (to && to->write(bytes, static_cast<size_t>(count)) != static_cast<size_t>(count)) {
                return HTTPC_ERROR_STREAM_WRITE;
            }
            if (text) {
                text->concat(reinterpret_cast<const char *>(bytes), static_cast<unsigned int>(count));
            }
            got += count;
            began = millis();
            continue;
        }
        if (!client_->connected()) {
            break;
        }
        if (millis() - began > timeout_) {
            return length < 0 ? got : HTTPC_ERROR_READ_TIMEOUT;
        }
        delay(1);
    }
    return got;
}

// The whole of what the server sent after its headers, however it was sent.
int HTTPClient::body(Stream *to, String *text) {
    if (!client_ || code_ <= 0) {
        return HTTPC_ERROR_NOT_CONNECTED;
    }
    if (encoding_ == HTTPC_TE_IDENTITY) {
        int got = piece(to, text, size_);
        if (size_ >= 0 && got >= 0 && got < size_) {
            return HTTPC_ERROR_CONNECTION_LOST;
        }
        return got;
    }
    // In pieces, each with its length before it in hexadecimal; a piece of none is the end.
    int total = 0;
    for (;;) {
        String head;
        if (!line(head)) {
            return HTTPC_ERROR_READ_TIMEOUT;
        }
        head.trim();
        int length = static_cast<int>(strtol(head.c_str(), nullptr, 16));
        if (length <= 0) {
            // What follows the last piece: lines, up to an empty one.
            while (line(head) && head.length() > 0) {
            }
            break;
        }
        int got = piece(to, text, length);
        if (got < 0) {
            return got;
        }
        if (got < length) {
            return HTTPC_ERROR_CONNECTION_LOST;
        }
        total += got;
        line(head);
    }
    return total;
}

int HTTPClient::writeToStream(Stream *stream) {
    if (!stream) {
        return fail(HTTPC_ERROR_NO_STREAM);
    }
    int got = body(stream, nullptr);
    return got < 0 ? fail(got) : got;
}

String HTTPClient::getString(void) {
    String text;
    if (size_ > 0) {
        text.reserve(static_cast<unsigned int>(size_));
    }
    body(nullptr, &text);
    return text;
}

String HTTPClient::errorToString(int error) {
    switch (error) {
        case 0: return String();
        case HTTPC_ERROR_CONNECTION_REFUSED: return F("connection refused");
        case HTTPC_ERROR_SEND_HEADER_FAILED: return F("send header failed");
        case HTTPC_ERROR_SEND_PAYLOAD_FAILED: return F("send payload failed");
        case HTTPC_ERROR_NOT_CONNECTED: return F("not connected");
        case HTTPC_ERROR_CONNECTION_LOST: return F("connection lost");
        case HTTPC_ERROR_NO_STREAM: return F("no stream");
        case HTTPC_ERROR_NO_HTTP_SERVER: return F("no HTTP server");
        case HTTPC_ERROR_TOO_LESS_RAM: return F("not enough ram");
        case HTTPC_ERROR_ENCODING: return F("Transfer-Encoding not supported");
        case HTTPC_ERROR_STREAM_WRITE: return F("Stream write error");
        case HTTPC_ERROR_READ_TIMEOUT: return F("read Timeout");
        default: return String();
    }
}
