#include "WebServer.h"

static const char WS_BASE64[] = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

static String ws_base64(const String &text) {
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
        out += WS_BASE64[(word >> 18) & 63];
        out += WS_BASE64[(word >> 12) & 63];
        out += at + 1 < length ? WS_BASE64[(word >> 6) & 63] : '=';
        out += at + 2 < length ? WS_BASE64[word & 63] : '=';
    }
    return out;
}

WebServer::WebServer(IPAddress addr, int port) : server_(addr, static_cast<uint16_t>(port)) {}

WebServer::WebServer(int port) : server_(static_cast<uint16_t>(port)) {}

WebServer::~WebServer() {
    close();
    while (routes_) {
        Route *next = routes_->next;
        delete routes_;
        routes_ = next;
    }
    forget_request();
    delete[] headers_;
}

void WebServer::begin() {
    close();
    // Who asks is kept of every request, so that a sketch can ask for a login.
    if (!headers_) {
        collectHeaders(nullptr, 0);
    }
    server_.begin();
}

void WebServer::begin(uint16_t port) {
    close();
    if (!headers_) {
        collectHeaders(nullptr, 0);
    }
    server_.begin(port);
}

void WebServer::close() {
    client_.stop();
    server_.end();
    status_ = HC_NONE;
}

void WebServer::on(const String &uri, THandlerFunction fn) {
    on(uri, HTTP_ANY, fn);
}

void WebServer::on(const String &uri, HTTPMethod method, THandlerFunction fn) {
    Route *route = new Route{uri, method, fn, nullptr};
    if (last_route_) {
        last_route_->next = route;
    } else {
        routes_ = route;
    }
    last_route_ = route;
}

void WebServer::on(const String &uri, HTTPMethod method, THandlerFunction fn, THandlerFunction ufn) {
    (void)ufn;
    on(uri, method, fn);
}

bool WebServer::removeRoute(const String &uri) {
    return removeRoute(uri, HTTP_ANY);
}

bool WebServer::removeRoute(const String &uri, HTTPMethod method) {
    bool removed = false;
    Route **link = &routes_;
    last_route_ = nullptr;
    while (*link) {
        Route *route = *link;
        if (route->uri == uri && (method == HTTP_ANY || route->method == method)) {
            *link = route->next;
            delete route;
            removed = true;
        } else {
            last_route_ = route;
            link = &route->next;
        }
    }
    return removed;
}

// Whoever has come is listened to; when what was asked has come whole, it is answered.
void WebServer::handleClient() {
    if (status_ == HC_NONE) {
        NetworkClient came = server_.accept();
        if (!came) {
            return;
        }
        client_ = came;
        status_ = HC_WAIT_READ;
        status_change_ = millis();
    }
    if (status_ == HC_WAIT_READ) {
        if (client_.available()) {
            client_.setTimeout(HTTP_MAX_DATA_WAIT);
            if (parse_request()) {
                head_sent_ = false;
                chunked_ = false;
                send_length_ = CONTENT_LENGTH_NOT_SET;
                handle_request();
            }
            client_.stop();
            status_ = HC_NONE;
            forget_request();
            return;
        }
        if (!client_.connected() || millis() - status_change_ > HTTP_MAX_DATA_WAIT) {
            client_.stop();
            status_ = HC_NONE;
        }
    }
}

bool WebServer::read_line(String &into) {
    into = "";
    unsigned long began = millis();
    for (;;) {
        int c = client_.read();
        if (c < 0) {
            if (!client_.connected() || millis() - began > HTTP_MAX_DATA_WAIT) {
                return false;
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
        if (into.length() > 4096) {
            return false;
        }
    }
}

void WebServer::forget_request() {
    delete[] args_;
    args_ = nullptr;
    arg_count_ = 0;
    if (!collect_all_) {
        for (int i = 0; i < header_count_; ++i) {
            headers_[i].value = "";
        }
    } else {
        header_count_ = 0;
    }
    path_arg_count_ = 0;
}

void WebServer::add_argument(const String &key, const String &value) {
    Pair *grown = new Pair[arg_count_ + 1];
    for (int i = 0; i < arg_count_; ++i) {
        grown[i] = args_[i];
    }
    grown[arg_count_].key = key;
    grown[arg_count_].value = value;
    delete[] args_;
    args_ = grown;
    ++arg_count_;
}

// What follows the question mark, or what a form sends: name=value&name=value.
void WebServer::parse_arguments(const String &data, bool more) {
    if (!more) {
        delete[] args_;
        args_ = nullptr;
        arg_count_ = 0;
    }
    unsigned int at = 0;
    while (at < data.length()) {
        int amp = data.indexOf('&', at);
        unsigned int end = amp < 0 ? data.length() : static_cast<unsigned int>(amp);
        String pair = data.substring(at, end);
        int equals = pair.indexOf('=');
        if (pair.length()) {
            if (equals < 0) {
                add_argument(urlDecode(pair), String());
            } else {
                add_argument(urlDecode(pair.substring(0, static_cast<unsigned int>(equals))), urlDecode(pair.substring(static_cast<unsigned int>(equals) + 1)));
            }
        }
        at = end + 1;
    }
}

void WebServer::keep_header(const String &name, const String &value) {
    for (int i = 0; i < header_count_; ++i) {
        if (headers_[i].key.equalsIgnoreCase(name)) {
            headers_[i].value = value;
            return;
        }
    }
    if (!collect_all_) {
        return;
    }
    if (header_count_ >= header_room_) {
        int room = header_room_ ? header_room_ * 2 : 8;
        Pair *grown = new Pair[room];
        for (int i = 0; i < header_count_; ++i) {
            grown[i] = headers_[i];
        }
        delete[] headers_;
        headers_ = grown;
        header_room_ = room;
    }
    headers_[header_count_].key = name;
    headers_[header_count_].value = value;
    ++header_count_;
}

bool WebServer::parse_request() {
    String text;
    if (!read_line(text)) {
        return false;
    }
    // "GET /led?state=on HTTP/1.1"
    int first = text.indexOf(' ');
    int second = first < 0 ? -1 : text.indexOf(' ', static_cast<unsigned int>(first) + 1);
    if (first < 0 || second < 0) {
        return false;
    }
    String method = text.substring(0, static_cast<unsigned int>(first));
    String target = text.substring(static_cast<unsigned int>(first) + 1, static_cast<unsigned int>(second));
    http10_ = text.endsWith("HTTP/1.0");
    if (method == "GET") {
        method_ = HTTP_GET;
    } else if (method == "POST") {
        method_ = HTTP_POST;
    } else if (method == "PUT") {
        method_ = HTTP_PUT;
    } else if (method == "DELETE") {
        method_ = HTTP_DELETE;
    } else if (method == "PATCH") {
        method_ = HTTP_PATCH;
    } else if (method == "HEAD") {
        method_ = HTTP_HEAD;
    } else if (method == "OPTIONS") {
        method_ = HTTP_OPTIONS;
    } else {
        return false;
    }
    int question = target.indexOf('?');
    String query;
    if (question >= 0) {
        query = target.substring(static_cast<unsigned int>(question) + 1);
        target = target.substring(0, static_cast<unsigned int>(question));
    }
    uri_ = urlDecode(target);
    parse_arguments(query, false);

    String type;
    host_ = "";
    content_length_ = 0;
    for (;;) {
        if (!read_line(text)) {
            return false;
        }
        if (text.length() == 0) {
            break;
        }
        int colon = text.indexOf(':');
        if (colon < 0) {
            continue;
        }
        String name = text.substring(0, static_cast<unsigned int>(colon));
        String value = text.substring(static_cast<unsigned int>(colon) + 1);
        value.trim();
        keep_header(name, value);
        if (name.equalsIgnoreCase("Content-Type")) {
            type = value;
        } else if (name.equalsIgnoreCase("Content-Length")) {
            content_length_ = static_cast<int>(value.toInt());
        } else if (name.equalsIgnoreCase("Host")) {
            host_ = value;
        }
    }
    if (content_length_ > 0) {
        if (content_length_ > 64 * 1024) {
            return false;
        }
        String body;
        body.reserve(static_cast<unsigned int>(content_length_));
        char piece[128];
        int left = content_length_;
        while (left > 0) {
            size_t got = client_.readBytes(piece, left > static_cast<int>(sizeof piece) ? sizeof piece : static_cast<size_t>(left));
            if (!got) {
                return false;
            }
            body.concat(piece, static_cast<unsigned int>(got));
            left -= static_cast<int>(got);
        }
        String lower = type;
        lower.toLowerCase();
        if (lower.startsWith("application/x-www-form-urlencoded")) {
            parse_arguments(body, true);
        }
        // What was sent, as it was sent: sketches read it as the argument named "plain".
        add_argument("plain", body);
    }
    return true;
}

// Whether what was asked for is what a route answers. A route may leave parts open with
// {}: "/pin/{}" answers "/pin/4", and pathArg(0) is then "4".
bool WebServer::matches(const Route &route) {
    if (route.method != HTTP_ANY && route.method != method_) {
        return false;
    }
    if (route.uri.indexOf("{}") < 0) {
        return route.uri == uri_;
    }
    path_arg_count_ = 0;
    unsigned int in_route = 0, in_uri = 0;
    while (in_route < route.uri.length()) {
        if (route.uri.startsWith("{}", in_route)) {
            int slash = uri_.indexOf('/', in_uri);
            unsigned int end = slash < 0 ? uri_.length() : static_cast<unsigned int>(slash);
            if (end == in_uri || path_arg_count_ >= 4) {
                return false;
            }
            path_args_[path_arg_count_++] = uri_.substring(in_uri, end);
            in_uri = end;
            in_route += 2;
        } else {
            if (in_uri >= uri_.length() || route.uri[in_route] != uri_[in_uri]) {
                return false;
            }
            ++in_route;
            ++in_uri;
        }
    }
    return in_uri == uri_.length();
}

void WebServer::handle_request() {
    response_headers_ = "";
    for (Route *route = routes_; route; route = route->next) {
        if (matches(*route)) {
            if (route->fn) {
                route->fn();
            }
            if (!head_sent_) {
                // A routine that sent nothing leaves the browser waiting: it is told so.
                send(200, "text/plain", "");
            }
            return;
        }
    }
    path_arg_count_ = 0;
    if (method_ == HTTP_OPTIONS && cors_) {
        sendHeader("Access-Control-Allow-Methods", "GET, POST, PUT, PATCH, DELETE, OPTIONS");
        sendHeader("Access-Control-Allow-Headers", "*");
        send(204);
        return;
    }
    if (not_found_) {
        not_found_();
        if (head_sent_) {
            return;
        }
    }
    send(404, "text/plain", String("Not found: ") + uri_);
}

bool WebServer::authenticate(const char *username, const char *password) {
    String given = header("Authorization");
    if (!given.startsWith("Basic ")) {
        return false;
    }
    given = given.substring(6);
    given.trim();
    return given == ws_base64(String(username) + ":" + password);
}

void WebServer::requestAuthentication(HTTPAuthMethod mode, const char *realm, const String &authFailMsg) {
    (void)mode;
    sendHeader("WWW-Authenticate", String("Basic realm=\"") + (realm ? realm : "Login Required") + "\"");
    send(401, "text/html", authFailMsg);
}

String WebServer::pathArg(unsigned int i) const {
    return i < static_cast<unsigned int>(path_arg_count_) ? path_args_[i] : String();
}

String WebServer::arg(const String &name) const {
    for (int i = 0; i < arg_count_; ++i) {
        if (args_[i].key == name) {
            return args_[i].value;
        }
    }
    return String();
}

String WebServer::arg(int i) const {
    return i >= 0 && i < arg_count_ ? args_[i].value : String();
}

String WebServer::argName(int i) const {
    return i >= 0 && i < arg_count_ ? args_[i].key : String();
}

bool WebServer::hasArg(const String &name) const {
    for (int i = 0; i < arg_count_; ++i) {
        if (args_[i].key == name) {
            return true;
        }
    }
    return false;
}

void WebServer::collectHeaders(const char *headerKeys[], const size_t headerKeysCount) {
    delete[] headers_;
    header_room_ = static_cast<int>(headerKeysCount) + 1;
    headers_ = new Pair[header_room_];
    header_count_ = 0;
    // Who asks is always kept: logging in needs it.
    headers_[header_count_++].key = "Authorization";
    for (size_t i = 0; i < headerKeysCount; ++i) {
        headers_[header_count_++].key = headerKeys[i];
    }
}

String WebServer::header(const String &name) const {
    for (int i = 0; i < header_count_; ++i) {
        if (headers_[i].key.equalsIgnoreCase(name)) {
            return headers_[i].value;
        }
    }
    return String();
}

String WebServer::header(int i) const {
    return i >= 0 && i < header_count_ ? headers_[i].value : String();
}

String WebServer::headerName(int i) const {
    return i >= 0 && i < header_count_ ? headers_[i].key : String();
}

bool WebServer::hasHeader(const String &name) const {
    for (int i = 0; i < header_count_; ++i) {
        if (headers_[i].key.equalsIgnoreCase(name) && headers_[i].value.length() > 0) {
            return true;
        }
    }
    return false;
}

void WebServer::sendHeader(const String &name, const String &value, bool first) {
    String line = name + ": " + value + "\r\n";
    if (first) {
        response_headers_ = line + response_headers_;
    } else {
        response_headers_ += line;
    }
}

void WebServer::prepare_header(String &response, int code, const char *content_type, size_t contentLength) {
    response = String("HTTP/1.") + (http10_ ? "0 " : "1 ") + String(code) + " " + responseCodeToString(code) + "\r\n";
    if (content_type && *content_type) {
        sendHeader("Content-Type", content_type, true);
    } else if (contentLength > 0 || send_length_ == CONTENT_LENGTH_UNKNOWN) {
        sendHeader("Content-Type", "text/html", true);
    }
    if (send_length_ == CONTENT_LENGTH_NOT_SET) {
        sendHeader("Content-Length", String(static_cast<unsigned long>(contentLength)));
    } else if (send_length_ != CONTENT_LENGTH_UNKNOWN) {
        sendHeader("Content-Length", String(static_cast<unsigned long>(send_length_)));
    } else if (!http10_) {
        // How much is to come is not known: it is sent in pieces, each with its length.
        chunked_ = true;
        sendHeader("Accept-Ranges", "none");
        sendHeader("Transfer-Encoding", "chunked");
    }
    if (cors_) {
        sendHeader("Access-Control-Allow-Origin", "*");
    }
    sendHeader("Connection", "close");
    response += response_headers_;
    response += "\r\n";
    response_headers_ = "";
}

void WebServer::send(int code, const char *content_type, const String &content) {
    String response;
    prepare_header(response, code, content_type, content.length());
    head_sent_ = true;
    client_.write(reinterpret_cast<const uint8_t *>(response.c_str()), response.length());
    if (content.length() && method_ != HTTP_HEAD) {
        sendContent(content);
    }
}

void WebServer::send(int code, char *content_type, const String &content) {
    send(code, static_cast<const char *>(content_type), content);
}

void WebServer::send(int code, const String &content_type, const String &content) {
    send(code, content_type.c_str(), content);
}

void WebServer::send(int code, const char *content_type, const char *content) {
    send(code, content_type, String(content ? content : ""));
}

void WebServer::send_P(int code, PGM_P content_type, PGM_P content) {
    send_P(code, content_type, content, content ? strlen(content) : 0);
}

void WebServer::send_P(int code, PGM_P content_type, PGM_P content, size_t contentLength) {
    String response;
    prepare_header(response, code, content_type, contentLength);
    head_sent_ = true;
    client_.write(reinterpret_cast<const uint8_t *>(response.c_str()), response.length());
    if (contentLength && method_ != HTTP_HEAD) {
        sendContent(content, contentLength);
    }
}

void WebServer::sendContent(const String &content) {
    sendContent(content.c_str(), content.length());
}

void WebServer::sendContent(const char *content, size_t contentLength) {
    if (chunked_) {
        char head[12];
        int digits = snprintf(head, sizeof head, "%x\r\n", static_cast<unsigned>(contentLength));
        client_.write(reinterpret_cast<const uint8_t *>(head), static_cast<size_t>(digits));
        if (contentLength) {
            client_.write(reinterpret_cast<const uint8_t *>(content), contentLength);
        }
        client_.write(reinterpret_cast<const uint8_t *>("\r\n"), 2);
        return;
    }
    if (contentLength) {
        client_.write(reinterpret_cast<const uint8_t *>(content), contentLength);
    }
}

String WebServer::urlDecode(const String &text) {
    String out;
    out.reserve(text.length());
    for (unsigned int i = 0; i < text.length(); ++i) {
        char c = text[i];
        if (c == '+') {
            out += ' ';
        } else if (c == '%' && i + 2 < text.length() && isxdigit(static_cast<unsigned char>(text[i + 1])) && isxdigit(static_cast<unsigned char>(text[i + 2]))) {
            char hex[3] = {text[i + 1], text[i + 2], 0};
            out += static_cast<char>(strtol(hex, nullptr, 16));
            i += 2;
        } else {
            out += c;
        }
    }
    return out;
}

String WebServer::responseCodeToString(int code) {
    switch (code) {
        case 100: return F("Continue");
        case 101: return F("Switching Protocols");
        case 200: return F("OK");
        case 201: return F("Created");
        case 202: return F("Accepted");
        case 204: return F("No Content");
        case 206: return F("Partial Content");
        case 301: return F("Moved Permanently");
        case 302: return F("Found");
        case 303: return F("See Other");
        case 304: return F("Not Modified");
        case 307: return F("Temporary Redirect");
        case 308: return F("Permanent Redirect");
        case 400: return F("Bad Request");
        case 401: return F("Unauthorized");
        case 403: return F("Forbidden");
        case 404: return F("Not Found");
        case 405: return F("Method Not Allowed");
        case 408: return F("Request Timeout");
        case 409: return F("Conflict");
        case 411: return F("Length Required");
        case 413: return F("Payload Too Large");
        case 414: return F("URI Too Long");
        case 415: return F("Unsupported Media Type");
        case 429: return F("Too Many Requests");
        case 500: return F("Internal Server Error");
        case 501: return F("Not Implemented");
        case 503: return F("Service Unavailable");
        default: return F("");
    }
}
