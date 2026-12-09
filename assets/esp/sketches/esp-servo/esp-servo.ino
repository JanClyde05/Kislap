// A page that turns a servo, for any board of the ESP32 family.
//
// The board joins the Wi-Fi and serves a page with a slider. Each time the slider is moved
// the page asks the board for /to?angle=..., and the board changes the width of the pulses
// it sends the servo: fifty a second, 544 microseconds for 0 degrees and 2400 for 180.
// No library is needed for those: the chip makes pulses by itself (ledcAttach, ledcWrite).
//
// The servo has a supply of its own: its signal wire is on GPIO 4, and its ground is joined
// to the ground of the board. In Kislap, press "Open its page" in the panel of the board.

#include <WiFi.h>
#include <WebServer.h>

const char *ssid = "Kislap";     // the name of your Wi-Fi. In Kislap any name is let in
const char *password = "";       // and its password

const int SERVO = 4;             // the signal wire of the servo
const int HERTZ = 50;            // pulses a second: one every 20 000 microseconds
const int BITS = 14;             // a pulse is counted in 16 384ths of that
WebServer server(80);
int angle = 90;

// Sends the servo to an angle: the pulse for it in microseconds, then as so many 16 384ths
// of the 20 000 microseconds from one pulse to the next.
void turnTo(int degrees) {
  angle = constrain(degrees, 0, 180);
  long pulse = map(angle, 0, 180, 544, 2400);
  ledcWrite(SERVO, pulse * (1L << BITS) / 20000);
  Serial.print("The servo is sent to ");
  Serial.print(angle);
  Serial.print(" degrees: pulses of ");
  Serial.print(pulse);
  Serial.println(" microseconds");
}

String page() {
  String html = "<!doctype html><html><head><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">";
  html += "<title>A servo on an ESP32</title>";
  html += "<style>body{font-family:sans-serif;text-align:center;margin-top:3em;background:#111;color:#eee}";
  html += "input{width:80%;max-width:28em;accent-color:#f5a524}</style></head><body>";
  html += "<h1>The servo is at <span id=\"at\">";
  html += String(angle);
  html += "</span>&deg;</h1>";
  html += "<input type=\"range\" min=\"0\" max=\"180\" value=\"";
  html += String(angle);
  html += "\" oninput=\"at.textContent=this.value;fetch('/to?angle='+this.value)\">";
  html += "<p>Move the slider, and watch the horn of the servo.</p></body></html>";
  return html;
}

void sendPage() {
  server.send(200, "text/html", page());
}

void moveIt() {
  if (server.hasArg("angle")) {
    turnTo(server.arg("angle").toInt());
  }
  server.send(200, "text/plain", String(angle));
}

void setup() {
  Serial.begin(115200);
  ledcAttach(SERVO, HERTZ, BITS);
  turnTo(90);

  WiFi.mode(WIFI_STA);
  WiFi.begin(ssid, password);
  Serial.print("Joining ");
  Serial.print(ssid);
  while (WiFi.status() != WL_CONNECTED) {
    delay(250);
    Serial.print(".");
  }
  Serial.println();

  server.on("/", sendPage);
  server.on("/to", moveIt);
  server.onNotFound([]() { server.send(404, "text/plain", "This board has no such page."); });
  server.begin();
  Serial.print("The page is at http://");
  Serial.print(WiFi.localIP());
  Serial.println("/");
}

void loop() {
  server.handleClient();
}
