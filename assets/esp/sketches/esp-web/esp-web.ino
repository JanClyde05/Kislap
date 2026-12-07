// A web page that switches a light, for any board of the ESP32 family.
//
// The board joins the Wi-Fi, starts a web server and says its address on its serial port.
// The page it serves has two buttons: each asks the board for /on or /off, and the LED on
// GPIO 4 follows. In Kislap, press "Open its page" in the panel of the board, and the
// page opens in the browser of this computer.

#include <WiFi.h>
#include <WebServer.h>
#include <ESPmDNS.h>

const char *ssid = "Kislap";     // the name of your Wi-Fi. In Kislap any name is let in
const char *password = "";       // and its password

const int LED = 4;               // an LED, through a resistor, to ground
WebServer server(80);
bool lit = false;
unsigned long asked = 0;

void show() {
  digitalWrite(LED, lit ? HIGH : LOW);
}

String page() {
  String html = "<!doctype html><html><head><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">";
  html += "<title>A light on an ESP32</title>";
  html += "<style>body{font-family:sans-serif;text-align:center;margin-top:3em;background:#111;color:#eee}";
  html += "a{display:inline-block;margin:.5em;padding:1em 2em;border-radius:.5em;background:#333;color:#eee;text-decoration:none;font-size:1.3em}";
  html += ".on{background:#f5a524;color:#111}</style></head><body>";
  html += "<h1>The light is ";
  html += lit ? "on" : "off";
  html += "</h1><p><a class=\"on\" href=\"/on\">Switch it on</a><a href=\"/off\">Switch it off</a></p>";
  html += "<p>Asked ";
  html += String(asked);
  html += " time(s) since the board started.</p></body></html>";
  return html;
}

void sendPage() {
  asked++;
  server.send(200, "text/html", page());
}

void switchOn() {
  lit = true;
  show();
  Serial.println("A browser asked for /on: the light is on");
  // Back to the page, so that it shows what the light now is.
  server.sendHeader("Location", "/");
  server.send(303);
}

void switchOff() {
  lit = false;
  show();
  Serial.println("A browser asked for /off: the light is off");
  server.sendHeader("Location", "/");
  server.send(303);
}

void sendState() {
  // For a program rather than a person: the state as JSON.
  server.send(200, "application/json", lit ? "{\"led\":1}" : "{\"led\":0}");
}

void setup() {
  Serial.begin(115200);
  pinMode(LED, OUTPUT);
  show();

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

  // A name for the board, so that others can find it as light.local.
  MDNS.begin("light");

  server.on("/", sendPage);
  server.on("/on", switchOn);
  server.on("/off", switchOff);
  server.on("/state", sendState);
  server.onNotFound([]() { server.send(404, "text/plain", "This board has no such page."); });
  server.begin();
  Serial.print("The web server is up: http://");
  Serial.print(WiFi.localIP());
  Serial.println("/");
}

void loop() {
  server.handleClient();
}
