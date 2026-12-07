#include "esp_now.h"

#include "Arduino.h"
#include "esp_system.h"

namespace {

bool begun = false;
esp_now_peer_info_t peers[ESP_NOW_MAX_TOTAL_PEER_NUM];
int peer_count = 0;
int fetch_at = 0;

esp_now_recv_cb_t on_received = nullptr;
void (*on_received_old)(const uint8_t *, const uint8_t *, int) = nullptr;
esp_now_send_cb_t on_sent = nullptr;
void (*on_sent_old)(const uint8_t *, esp_now_send_status_t) = nullptr;

int peer_at(const uint8_t *address) {
    for (int i = 0; i < peer_count; ++i) {
        if (memcmp(peers[i].peer_addr, address, ESP_NOW_ETH_ALEN) == 0) {
            return i;
        }
    }
    return -1;
}

esp_err_t send_to(const uint8_t *address, const uint8_t *data, size_t len) {
    uint8_t frame[ESP_NOW_ETH_ALEN + ESP_NOW_MAX_DATA_LEN];
    memcpy(frame, address, ESP_NOW_ETH_ALEN);
    memcpy(frame + ESP_NOW_ETH_ALEN, data, len);
    long sent = kislap_radio(KISLAP_NOW_SEND, 0, 0, frame, ESP_NOW_ETH_ALEN + len, nullptr, 0, nullptr);
    return sent == 0 ? ESP_OK : ESP_ERR_ESPNOW_INTERNAL;
}

}  // namespace

extern "C" {

// A frame has come: who sent it, who it was for, how strong, the channel, and its bytes.
void kislap_now_received(const uint8_t *bytes, size_t length) {
    if (length < 14) {
        return;
    }
    static uint8_t from[6], to[6];
    static wifi_pkt_rx_ctrl_t how;
    memcpy(from, bytes, 6);
    memcpy(to, bytes + 6, 6);
    memset(&how, 0, sizeof how);
    how.rssi = static_cast<int8_t>(bytes[12]);
    how.channel = bytes[13];
    how.timestamp = static_cast<uint32_t>(kislap_micros());
    how.sig_len = static_cast<uint16_t>(length - 14);
    if (on_received) {
        esp_now_recv_info_t info = {from, to, &how};
        on_received(&info, bytes + 14, static_cast<int>(length - 14));
    } else if (on_received_old) {
        on_received_old(from, bytes + 14, static_cast<int>(length - 14));
    }
}

// A frame that was sent has arrived, or has not: who it was for, and which.
void kislap_now_sent(const uint8_t *bytes, size_t length) {
    if (length < 7) {
        return;
    }
    static uint8_t to[6], own[6];
    memcpy(to, bytes, 6);
    esp_now_send_status_t status = bytes[6] ? ESP_NOW_SEND_SUCCESS : ESP_NOW_SEND_FAIL;
    if (on_sent) {
        esp_read_mac(own, ESP_MAC_WIFI_STA);
        wifi_tx_info_t info = {};
        info.des_addr = to;
        info.src_addr = own;
        info.ifidx = WIFI_IF_STA;
        info.tx_status = bytes[6] ? WIFI_SEND_SUCCESS : WIFI_SEND_FAIL;
        on_sent(&info, status);
    } else if (on_sent_old) {
        on_sent_old(to, status);
    }
}

esp_err_t esp_now_init(void) {
    kislap_radio_start();
    if (kislap_radio(KISLAP_NOW_BEGIN, 0, 0, nullptr, 0, nullptr, 0, nullptr) != 0) {
        // As on the chip: without the radio switched on there is nothing to begin on.
        Serial.printf("E (%lu) ESPNOW: the radio is off. Call WiFi.mode(WIFI_STA) before esp_now_init().\r\n", millis());
        return ESP_ERR_ESPNOW_INTERNAL;
    }
    begun = true;
    return ESP_OK;
}

esp_err_t esp_now_deinit(void) {
    kislap_radio(KISLAP_NOW_END, 0, 0, nullptr, 0, nullptr, 0, nullptr);
    begun = false;
    peer_count = 0;
    on_received = nullptr;
    on_received_old = nullptr;
    on_sent = nullptr;
    on_sent_old = nullptr;
    return ESP_OK;
}

esp_err_t esp_now_get_version(uint32_t *version) {
    if (!version) {
        return ESP_ERR_ESPNOW_ARG;
    }
    *version = 1;
    return ESP_OK;
}

esp_err_t esp_now_register_recv_cb(esp_now_recv_cb_t cb) {
    if (!begun) {
        return ESP_ERR_ESPNOW_NOT_INIT;
    }
    on_received = cb;
    on_received_old = nullptr;
    return ESP_OK;
}

esp_err_t esp_now_unregister_recv_cb(void) {
    on_received = nullptr;
    on_received_old = nullptr;
    return ESP_OK;
}

esp_err_t esp_now_register_send_cb(esp_now_send_cb_t cb) {
    if (!begun) {
        return ESP_ERR_ESPNOW_NOT_INIT;
    }
    on_sent = cb;
    on_sent_old = nullptr;
    return ESP_OK;
}

esp_err_t esp_now_unregister_send_cb(void) {
    on_sent = nullptr;
    on_sent_old = nullptr;
    return ESP_OK;
}

esp_err_t esp_now_send(const uint8_t *peer_addr, const uint8_t *data, size_t len) {
    if (!begun) {
        return ESP_ERR_ESPNOW_NOT_INIT;
    }
    if (!data || len == 0 || len > ESP_NOW_MAX_DATA_LEN) {
        return ESP_ERR_ESPNOW_ARG;
    }
    if (!peer_addr) {
        // To no one by name is to every peer there is.
        if (peer_count == 0) {
            return ESP_ERR_ESPNOW_NOT_FOUND;
        }
        esp_err_t result = ESP_OK;
        for (int i = 0; i < peer_count; ++i) {
            esp_err_t one = send_to(peers[i].peer_addr, data, len);
            if (one != ESP_OK) {
                result = one;
            }
        }
        return result;
    }
    // The chip sends only to an address it has been told of.
    if (peer_at(peer_addr) < 0) {
        return ESP_ERR_ESPNOW_NOT_FOUND;
    }
    return send_to(peer_addr, data, len);
}

esp_err_t esp_now_add_peer(const esp_now_peer_info_t *peer) {
    if (!begun) {
        return ESP_ERR_ESPNOW_NOT_INIT;
    }
    if (!peer) {
        return ESP_ERR_ESPNOW_ARG;
    }
    if (peer_at(peer->peer_addr) >= 0) {
        return ESP_ERR_ESPNOW_EXIST;
    }
    if (peer_count >= ESP_NOW_MAX_TOTAL_PEER_NUM) {
        return ESP_ERR_ESPNOW_FULL;
    }
    peers[peer_count++] = *peer;
    return ESP_OK;
}

esp_err_t esp_now_del_peer(const uint8_t *peer_addr) {
    if (!begun) {
        return ESP_ERR_ESPNOW_NOT_INIT;
    }
    int at = peer_addr ? peer_at(peer_addr) : -1;
    if (at < 0) {
        return ESP_ERR_ESPNOW_NOT_FOUND;
    }
    for (int i = at; i + 1 < peer_count; ++i) {
        peers[i] = peers[i + 1];
    }
    --peer_count;
    return ESP_OK;
}

esp_err_t esp_now_mod_peer(const esp_now_peer_info_t *peer) {
    if (!begun) {
        return ESP_ERR_ESPNOW_NOT_INIT;
    }
    int at = peer ? peer_at(peer->peer_addr) : -1;
    if (at < 0) {
        return ESP_ERR_ESPNOW_NOT_FOUND;
    }
    peers[at] = *peer;
    return ESP_OK;
}

esp_err_t esp_now_set_peer_rate_config(const uint8_t *peer_addr, esp_now_rate_config_t *config) {
    (void)config;
    return peer_addr && peer_at(peer_addr) >= 0 ? ESP_OK : ESP_ERR_ESPNOW_NOT_FOUND;
}

esp_err_t esp_now_get_peer(const uint8_t *peer_addr, esp_now_peer_info_t *peer) {
    int at = peer_addr ? peer_at(peer_addr) : -1;
    if (at < 0 || !peer) {
        return ESP_ERR_ESPNOW_NOT_FOUND;
    }
    *peer = peers[at];
    return ESP_OK;
}

esp_err_t esp_now_fetch_peer(bool from_head, esp_now_peer_info_t *peer) {
    if (from_head) {
        fetch_at = 0;
    }
    if (!peer || fetch_at >= peer_count) {
        return ESP_ERR_ESPNOW_NOT_FOUND;
    }
    *peer = peers[fetch_at++];
    return ESP_OK;
}

bool esp_now_is_peer_exist(const uint8_t *peer_addr) {
    return peer_addr && peer_at(peer_addr) >= 0;
}

esp_err_t esp_now_get_peer_num(esp_now_peer_num_t *num) {
    if (!num) {
        return ESP_ERR_ESPNOW_ARG;
    }
    num->total_num = peer_count;
    num->encrypt_num = 0;
    for (int i = 0; i < peer_count; ++i) {
        if (peers[i].encrypt) {
            ++num->encrypt_num;
        }
    }
    return ESP_OK;
}

esp_err_t esp_now_set_pmk(const uint8_t *pmk) {
    return pmk ? ESP_OK : ESP_ERR_ESPNOW_ARG;
}

esp_err_t esp_now_set_wake_window(uint16_t window) {
    (void)window;
    return ESP_OK;
}

}  // extern "C"

esp_err_t esp_now_register_recv_cb(void (*cb)(const uint8_t *mac_addr, const uint8_t *data, int data_len)) {
    if (!begun) {
        return ESP_ERR_ESPNOW_NOT_INIT;
    }
    on_received_old = cb;
    on_received = nullptr;
    return ESP_OK;
}

esp_err_t esp_now_register_send_cb(void (*cb)(const uint8_t *mac_addr, esp_now_send_status_t status)) {
    if (!begun) {
        return ESP_ERR_ESPNOW_NOT_INIT;
    }
    on_sent_old = cb;
    on_sent = nullptr;
    return ESP_OK;
}
