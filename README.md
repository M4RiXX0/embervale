# Embervale

Voxelowe RPG fantasy w Rust i Bevy 0.17.3 do gry solo lub w sieci lokalnej.
W przetrwaniu przemierzasz górskie hale i mokradła, tropisz zwierzęta i polujesz,
pływasz w jeziorach, składasz narzędzia, uprawiasz rośliny i odkrywasz podziemne korytarze. W trybie kreatywnym możesz latać i budować bez limitu materiałów.
Gra działa na komputerze, w polskiej i angielskiej wersji językowej.
Aby zagrać razem, włącz udostępnianie przy tworzeniu świata lub w pauzie.
Pozostali gracze wybierają **Multiplayer · LAN** i nazwę świata.
Udostępniony świat możesz też uruchomić [bez okna gry](docs/lan.md#serwer-dedykowany).
Zobacz [zasady gry w sieci](docs/rozgrywka.md#multiplayer-w-sieci-lokalnej)
oraz [plany rozwoju](DESIGN.md).

## Uruchamianie ze źródeł

Zainstaluj aktualny stabilny Rust z Cargo (edycja 2024) oraz
[biblioteki systemowe](CONTRIBUTING.md). Z katalogu z `Cargo.toml` uruchom grę.

```sh
cargo run --locked --release
```

Pierwsza kompilacja Bevy może potrwać kilka minut. Do gry potrzebujesz sesji
graficznej i sterownika GPU. Gotowe zasoby są w repozytorium.
Do testów programistycznych z oddzielnymi zapisami służy `python3 tools/dev.py play`.

## Pierwsze kroki

1. W menu wybierz **Edytuj postać**, ustaw rasę i wygląd, a potem zapisz postać.
2. Wybierz **Graj → Nowy świat** i tryb gry. Do pierwszej próby wystarczą domyślne granice.
3. W przetrwaniu odłóż narzędzia i przytrzymaj LPM na każdym znalezisku. Zbierz
   patyk, krzemień i trzy kępy trawy. W **E → Warsztat → Materiały** zrób linę,
   a potem w zakładce **Krzemień** wybierz kilof.
4. U gospodarza **F6** zapisuje świat. **Esc**, następnie **M** kończy sesję i wraca do menu.

[Przewodnik gracza](docs/rozgrywka.md) opisuje postać, światy, odzyskiwanie zapisów,
rozwój, magię, ekwipunek, drzewa i skrzynie. [Ustawienia grafiki](docs/graphics.md)
pomogą dobrać rozdzielczość i jakość obrazu.

## Język / Language

Otwórz **Ustawienia → Język** w menu głównym albo w pauzie (Esc) i wybierz **Polski** lub **English**.
Zmiana działa od razu we wszystkich światach. Domyślny język to polski.
Ustawienie `language.ron` znajduje się obok ustawień grafiki w katalogu danych.

Open **Settings → Language** from the main menu or the pause menu (Esc) and select **English** or **Polski**.
The language is saved separately from your worlds. Custom world names never change.

## Sterowanie domyślne

LPM i PPM oznaczają lewy i prawy przycisk myszy. Klawisze zmienisz w menu **Sterowanie**.

| Klawisz | Działanie |
| --- | --- |
| M | Otwórz lub zamknij mapę okolicy (320 × 320 bloków) |
| LPM / PPM na mapie | Wskaż cel lub usuń znacznik |
| F1 | Ukryj lub pokaż HUD i model gracza |
| F3 | FPS, czas klatki, CPU i GPU, poziom redukcji detali, pozycja, siatki i zadania |
| Wznów / Esc w pauzie | Powrót do gry i przejęcie myszy |
| WASD | Ruch (chód: 4,5 kratki/s) |
| Mysz | Rozglądanie |
| F | Włącz / wyłącz lot w trybie kreatywnym |
| Spacja | Skok, wznoszenie lub wypływanie na powierzchnię |
| Ctrl (przytrzymaj) | Sprint do 7 kratek/s lub turbo w locie |
| Shift (przytrzymaj) | Kucanie (1,8 kratki/s) z ochroną krawędzi, opadanie w locie lub nurkowanie |
| E | Postać i plecak. Czas w świecie nadal płynie |
| Enter po śmierci | Odrodzenie przy palenisku lub na starcie świata |
| G | Napij się, patrząc na wodę (przetrwanie) |
| PPM z bukłakiem | Napełnij przy wodzie lub napij się z pełnego bukłaka |
| PPM na ognisku lub palenisku | Otwórz panel, dołóż opał, upiecz lub odbierz posiłek |
| PPM na stole | Otwórz receptury narzędziowe lub płatnerskie |
| Shift + PPM pustą dłonią na palenisku | Ustaw lub usuń punkt odrodzenia |
| Q / Ctrl + Q | Wyrzuć przedmiot / cały stos |
| LPM / PPM | Kopanie lub zbieranie / budowa lub interakcja. Przytrzymaj PPM, aby zebrać owoce |
| 1–9 / rolka | Wybór miejsca na pasku |
| Środkowy przycisk | Kreatywny — kopiowanie bloku. Przetrwanie — przytrzymaj, wskaż czar i puść |
| R | Rzuć wybrane zaklęcie |
| X / Z | Usiądź / połóż się |
| C / V | Wytwórz deski / cegły |
| F5 | Zmień perspektywę |
| F6 | Zapisz świat (gospodarz) |
| F11 lub Alt + Enter | Przełącz okno i pełny ekran |
| Esc w grze | Otwórz menu i uwolnij mysz. Zatrzymuje symulację tylko u gospodarza bez gości |
| T | Zatrzymaj lub wznów cykl dnia i nocy |
| Z, potem PPM pustą ręką przy ogniu | Prześpij noc przy rozpalonym palenisku bez jedzenia |
| Strzałki lewo / prawo | Ręczna zmiana pory dnia |
| Zamknięcie okna | Wyjście |

## Gdzie są zapisy

| System | Grafika i budowanie | Domyślny katalog danych w wydaniu z paczki |
|---|---|---|
| Windows | DX12 lub Vulkan, Rust MSVC i Visual Studio Build Tools z C++ | `%LOCALAPPDATA%\Embervale` |
| macOS | Metal, Rust i Xcode Command Line Tools | `~/Library/Application Support/Embervale` |
| Linux | Vulkan, X11 lub Wayland, pkg-config i biblioteki okien oraz ALSA | `$XDG_DATA_HOME/Embervale` lub `~/.local/share/Embervale` |

Jeżeli obok `assets` jest `portable.txt`, katalog `saves-v1.0` lub `Cargo.toml`, dane są
zapisywane lokalnie obok zasobów. Możesz wymusić inny katalog zmienną `EMBERVALE_DATA`.

Aby przenieść dane, zamknij grę i skopiuj katalog `saves-v1.0` oraz istniejące
pliki `graphics.ron`, `controls.ron`, `character.ron`, `language.ron` i `lan-id`.
Gra odczytuje wyłącznie format **1.0**. Pliki z wcześniejszych testów pozostają w swoim katalogu.
W nowym świecie znajdziesz kontynenty oddzielone głębokimi oceanami, góry sięgające
Y = 400–450 i jaskinie prowadzące do skały macierzystej na Y = −256.
Nie uruchamiaj dwóch instancji na tych samych zapisach.

## Instalatory i archiwa przenośne

- **Windows x64:** uruchom `Embervale-…-Windows-x64-Setup.exe`. Instalator PL/EN
  tworzy skrót w menu Start i opcjonalnie na pulpicie. Instaluje grę tylko dla
  bieżącego użytkownika w `%LOCALAPPDATA%\Programs\Embervale`. Usuń ją przez
  ustawienia aplikacji Windows. Zapisy pozostają poza katalogiem instalacji.
- **Linux amd64:** w katalogu pobierania wykonaj np. `sudo apt install ./embervale_0.1.0_amd64.deb`
  (dopasuj wersję). Uruchom z menu gier lub poleceniem `embervale`. Usuwanie:
  `sudo apt remove embervale`. Jeśli system ma starsze biblioteki niż komputer,
  na którym zbudowano paczkę, może być potrzebna lokalna kompilacja.
- **Bez instalacji:** wypakuj całe archiwum `*-portable.zip` (Windows) lub
  `*-portable.tar.gz` (Linux, macOS). Uruchom plik wykonywalny w katalogu `Embervale`.
  Jeżeli chcesz trzymać zapisy przy grze, utwórz tam pusty plik `portable.txt`.

Do podmiany tekstur najwygodniejsza jest wersja przenośna. Aktualizacja instalacji
może nadpisać zmienione pliki `assets`.

## Praca nad projektem

Narzędzia wymagają Pythona 3.11+. Generatory obrazów używają też Pillow.
Instrukcje dla agentów AI są w pliku `AGENTS.md` w repozytorium.

| Zadanie | Polecenie w katalogu repozytorium |
| --- | --- |
| Katalog projektu, gałąź, zmiany i kopie robocze | `python3 tools/dev.py status` |
| Szybka kontrola kompilacji i formatu | `python3 tools/dev.py check --quick` |
| Pełna kontrola jak w CI | `python3 tools/dev.py check` |
| Zrzuty HUD-u i koła zaklęć | `python3 tools/dev.py smoke hud welcome energy drink spellbook bindings --shot` |
| Obrażenia, śmierć, odrodzenie i bieg | `python3 tools/dev.py smoke hurt death return revival sprint --shot` |
| Pory roku nad jeziorem | `python3 tools/dev.py smoke spring summer autumn winter --shot` |
| Szczyty, odsłonięte skały i uroczysko | `python3 tools/dev.py smoke ranges cliffs hollow --shot` |
| Statystyki narzędzi i postęp poziomu | `python3 tools/dev.py smoke tooltip meal chest weapons training --shot` |
| Fauna, pasek zdrowia i łupy | `python3 tools/dev.py smoke hunt charge wildlife flight shoal herring --shot` |
| Polana przed budową i po postawieniu domu testowego | `python3 tools/dev.py smoke panorama cabin --shot` |
| Zejście do jaskini i skała macierzysta | `python3 tools/dev.py smoke cave bedrock --shot` |
| Ekran, cienie i lot nad chmurami | `python3 tools/dev.py smoke display shadows above valley --shot` |
| Warsztat obozowy i pieczenie | `python3 tools/dev.py smoke campcraft hearth cooking --shot` |
| Podgląd biomów, wody i mapy | `python3 tools/dev.py smoke lake dive map --shot` |
| Podgląd generowanych tekstur bez nadpisywania zasobów | `python3 tools/generate.py all` |
| Pomiary CPU z medianami | `python3 tools/dev.py bench` |
| Kompilacja i paczka na bieżący system | `python3 tools/dev.py package` |

GitHub Actions wykonuje kontrole po pushu, dla pull requestów i na żądanie.
Paczki powstają lokalnie. Na Windows możesz zastąpić `python3` przez `py -3`.

- [Przygotowanie środowiska, mapa kodu i testy](CONTRIBUTING.md)
- [Dane gry i balans w RON](docs/game-data.md)
- [Podmiana tekstur, atlas i generatory PNG](docs/zasoby.md)
- [Wydajność i pomiary renderowania](docs/wydajnosc.md)
