// Your own page that works a circuit as it happens: a web server, and a WebSocket beside it.
//
// The board joins the Wi-Fi and serves one page, on port 80. The page then opens a
// WebSocket to the board, on port 81: a line that stays open, on which either side speaks
// whenever it has something to say. The page is never asked for again.
//
//   the page says   "led 180"   its slider was moved: the LED is dimmed to 180 of 255
//   the board says  "led 180"   to every page that is open, so that all their sliders agree
//   the board says  "knob 42"   the knob was turned: it is 42 % of the way round
//   the board says  "boot 1"    its BOOT button went down ("boot 0": it was let go)
//
// The circuit: an LED through 220 ohms from GPIO 7 to ground; a 10 k knob between ground and
// 3.3 V with 3.3 k above it, its middle leg on GPIO 3. (The 3.3 k keeps the top of the knob
// at 2.5 V, which is as much as an ESP32-C3 measures.)
//
// In Kislap: select the board and press "Open its page". Turn the knob with the wheel of
// the mouse, and hold BOOT on the board. Open the page twice to see both follow.
//
// The library is "WebSockets" by Markus Sattler. It comes with Kislap; for a real board,
// install it in the Arduino IDE (Tools, Manage Libraries).

#include <WiFi.h>
#include <WebServer.h>
#include <WebSocketsServer.h>
#include <ESPmDNS.h>

const char *ssid = "Kislap";     // the name of your Wi-Fi. In Kislap any name is let in
const char *password = "";       // and its password

#if defined(CONFIG_IDF_TARGET_ESP32)
const int LED = 4;               // on an ESP32 DevKit: D4,
const int KNOB = 34;             // and D34, one of the pins that can measure
#else
const int LED = 7;
const int KNOB = 3;
#endif
const float KNOB_TOP = 2480.0;   // millivolts at the middle leg with the knob fully round

// The core of Espressif names the pin of the BOOT button since its version 3.1.
#ifndef BOOT_PIN
#if defined(CONFIG_IDF_TARGET_ESP32C3) || defined(CONFIG_IDF_TARGET_ESP32C6)
#define BOOT_PIN 9
#else
#define BOOT_PIN 0
#endif
#endif

WebServer server(80);            // the page
WebSocketsServer line(81);       // the line that stays open

int brightness = 0;              // of the LED: 0 to 255
int knob = -1;                   // 0 to 100, as it was last told
int boot = -1;                   // 1 while the button is down

// The page. It is sent once; everything after that goes over the WebSocket.
const char PAGE[] PROGMEM = R"PAGE(<!doctype html>
<html>
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>A board on a WebSocket</title>
<style>
  body { font-family: sans-serif; background: #111; color: #eee; max-width: 26em; margin: 2em auto; padding: 0 1em; }
  h1 { font-size: 1.4em; }
  .card { background: #1c1c20; border-radius: .6em; padding: 1em; margin: 1em 0; }
  input { width: 100%; accent-color: #f5a524; }
  .bar { height: .8em; background: #333; border-radius: .4em; overflow: hidden; margin-top: .6em; }
  .bar div { height: 100%; width: 0; background: #4da3ff; transition: width .15s; }
  .dot { display: inline-block; width: .8em; height: .8em; border-radius: 50%; background: #444; margin-right: .5em; }
  .dot.on { background: #f5a524; }
  small { color: #999; }
</style>
</head>
<body>
<h1>A board on a WebSocket</h1>
<p><span class="dot" id="linked"></span><span id="state">Connecting to the board</span></p>
<div class="card">
  <label for="led">The LED: <b id="ledSays">0</b> of 255</label>
  <input id="led" type="range" min="0" max="255" value="0">
</div>
<div class="card">
  The knob: <b id="knobSays">0</b> %
  <div class="bar"><div id="knob"></div></div>
</div>
<div class="card"><span class="dot" id="boot"></span>The BOOT button of the board</div>
<small><span id="count">0</span> messages from the board so far. The last: <code id="last">none yet</code></small>
<script>
  var socket;
  var count = 0;
  function show(id, text) { document.getElementById(id).textContent = text; }
  function light(id, on) { document.getElementById(id).className = on ? 'dot on' : 'dot'; }
  function connect() {
    // The socket is on the board this page came from, one port above the page.
    socket = new WebSocket('ws://' + location.hostname + ':81/');
    socket.onopen = function () { show('state', 'On the line with the board'); light('linked', true); };
    socket.onclose = function () {
      show('state', 'The line is closed. Trying again');
      light('linked', false);
      setTimeout(connect, 1000);
    };
    socket.onmessage = function (event) {
      count++;
      show('count', count);
      show('last', event.data);
      var words = event.data.split(' ');
      if (words[0] == 'led') {
        document.getElementById('led').value = words[1];
        show('ledSays', words[1]);
      } else if (words[0] == 'knob') {
        show('knobSays', words[1]);
        document.getElementById('knob').style.width = words[1] + '%';
      } else if (words[0] == 'boot') {
        light('boot', words[1] == '1');
      }
    };
  }
  document.getElementById('led').oninput = function () {
    show('ledSays', this.value);
    if (socket.readyState == 1) socket.send('led ' + this.value);
  };
  connect();
</script>
</body>
</html>
)PAGE";

// Says one thing to every page that is open.
void tell(const char *what, int value) {
  char words[24];
  snprintf(words, sizeof(words), "%s %d", what, value);
  line.broadcastTXT(words);
}

// Says one thing to one page.
void tellOne(uint8_t who, const char *what, int value) {
  char words[24];
  snprintf(words, sizeof(words), "%s %d", what, value);
  line.sendTXT(who, words);
}

// The library calls this when something happens on the line: `who` is the number of the
// page, counted from 0.
void onLine(uint8_t who, WStype_t what, uint8_t *said, size_t length) {
  if (what == WStype_CONNECTED) {
    Serial.printf("Page %u is on the line\n", who);
    // It is told how things stand.
    tellOne(who, "led", brightness);
    tellOne(who, "knob", knob);
    tellOne(who, "boot", boot);
  } else if (what == WStype_DISCONNECTED) {
    Serial.printf("Page %u has left the line\n", who);
  } else if (what == WStype_TEXT) {
    int value;
    if (sscanf((const char *)said, "led %d", &value) == 1) {
      brightness = constrain(value, 0, 255);
      analogWrite(LED, brightness);
      Serial.printf("Page %u says: led %d\n", who, brightness);
      tell("led", brightness);
    } else {
      Serial.printf("Page %u says something else: %s\n", who, (const char *)said);
    }
  }
}

void setup() {
  Serial.begin(115200);
  pinMode(LED, OUTPUT);
  pinMode(BOOT_PIN, INPUT_PULLUP);
  analogWrite(LED, brightness);

  WiFi.mode(WIFI_STA);
  WiFi.begin(ssid, password);
  Serial.println();
  Serial.print("Joining ");
  Serial.print(ssid);
  while (WiFi.status() != WL_CONNECTED) {
    delay(250);
    Serial.print(".");
  }
  Serial.println();
  Serial.print("On the network as ");
  Serial.println(WiFi.localIP());
  MDNS.begin("panel");           // others find it as panel.local

  server.on("/", []() { server.send_P(200, "text/html", PAGE); });
  server.onNotFound([]() { server.send(404, "text/plain", "This board has no such page."); });
  server.begin();
  line.begin();
  line.onEvent(onLine);
  Serial.print("The page is at http://");
  Serial.print(WiFi.localIP());
  Serial.print("/ and its WebSocket at ws://");
  Serial.print(WiFi.localIP());
  Serial.println(":81/");
}

void loop() {
  server.handleClient();
  line.loop();

  // Twenty times a second: has the knob been turned, or the button pressed?
  static unsigned long looked = 0;
  if (millis() - looked >= 50) {
    looked = millis();
    int now = constrain((int)(analogReadMilliVolts(KNOB) * 100.0 / KNOB_TOP + 0.5), 0, 100);
    // One step more or less is the noise of a measurement, not a hand on the knob.
    if (knob < 0 || abs(now - knob) >= 2 || (now != knob && (now == 0 || now == 100))) {
      knob = now;
      tell("knob", knob);
    }
    int down = digitalRead(BOOT_PIN) == LOW ? 1 : 0;
    if (down != boot) {
      boot = down;
      tell("boot", boot);
    }
  }
}
