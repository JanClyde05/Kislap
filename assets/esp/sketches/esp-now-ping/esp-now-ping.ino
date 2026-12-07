// Two boards that talk with no network at all: ESP-NOW.
//
// Put this same sketch on two boards (or more). Once a second each calls out to everyone
// who listens. A board that hears a call answers the caller alone, and the caller counts
// the answers and blinks its LED on GPIO 4 for each. Every frame is told as delivered or
// not: take one board away and the other says that nobody answers.

#include <WiFi.h>
#include <esp_now.h>

const int LED = 4;
uint8_t everyone[6] = {0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF};

// What is sent: whether it is a call or an answer, and the number of the call.
struct Message {
  char kind;
  uint32_t number;
};

uint32_t calls = 0;
volatile uint32_t answers = 0;
volatile unsigned long blinkUntil = 0;

void printAddress(const uint8_t *mac) {
  Serial.printf("%02X:%02X:%02X:%02X:%02X:%02X", mac[0], mac[1], mac[2], mac[3], mac[4], mac[5]);
}

// Run by the radio when a frame has come.
void onReceive(const esp_now_recv_info_t *info, const uint8_t *data, int length) {
  Message message;
  if (length != sizeof(message)) {
    return;
  }
  memcpy(&message, data, sizeof(message));
  if (message.kind == 'C') {
    // A call: the caller is answered alone. The radio sends only to addresses it has
    // been told of, so the caller is added first.
    if (!esp_now_is_peer_exist(info->src_addr)) {
      esp_now_peer_info_t peer = {};
      memcpy(peer.peer_addr, info->src_addr, 6);
      esp_now_add_peer(&peer);
    }
    Message answer = {'A', message.number};
    esp_now_send(info->src_addr, (const uint8_t *)&answer, sizeof(answer));
    Serial.print("Call ");
    Serial.print(message.number);
    Serial.print(" heard from ");
    printAddress(info->src_addr);
    Serial.println(": answered");
  } else if (message.kind == 'A') {
    answers = answers + 1;
    blinkUntil = millis() + 100;
    Serial.print("Answer to call ");
    Serial.print(message.number);
    Serial.print(" from ");
    printAddress(info->src_addr);
    Serial.println();
  }
}

// Run by the radio when a frame that was sent to one board has arrived, or has not.
void onSent(const esp_now_send_info_t *info, esp_now_send_status_t status) {
  if (status != ESP_NOW_SEND_SUCCESS) {
    Serial.print("A frame to ");
    printAddress(info->des_addr);
    Serial.println(" was not delivered");
  }
}

void setup() {
  Serial.begin(115200);
  pinMode(LED, OUTPUT);

  // ESP-NOW rides on the Wi-Fi radio: it has to be on, but joins nothing.
  WiFi.mode(WIFI_STA);
  Serial.println();
  Serial.print("This board is ");
  Serial.println(WiFi.macAddress());

  if (esp_now_init() != ESP_OK) {
    Serial.println("ESP-NOW did not start");
    return;
  }
  esp_now_register_recv_cb(onReceive);
  esp_now_register_send_cb(onSent);

  esp_now_peer_info_t all = {};
  memcpy(all.peer_addr, everyone, 6);
  esp_now_add_peer(&all);
}

void loop() {
  static unsigned long last = 0;
  if (millis() - last >= 1000) {
    last = millis();
    if (calls > 0 && answers == 0 && calls % 5 == 0) {
      Serial.println("Nobody answers. Is the other board there?");
    }
    calls++;
    Message call = {'C', calls};
    esp_now_send(everyone, (const uint8_t *)&call, sizeof(call));
  }
  digitalWrite(LED, millis() < blinkUntil ? HIGH : LOW);
}
