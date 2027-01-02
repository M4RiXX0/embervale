# Praca nad Embervale

Przed dodaniem lub zmianą mechaniki przeczytaj [DESIGN.md](DESIGN.md).

## Środowisko

Użyj stabilnego Rusta z Cargo (edycja 2024) oraz Pythona 3.11+ do narzędzi.
Jeśli masz rustup, komponenty do kontroli kodu dodasz jednym poleceniem.

```sh
rustup component add rustfmt clippy
```

Na Ubuntu i Debianie zainstaluj biblioteki okien i ALSA używane przez Bevy.

```sh
sudo apt-get update
sudo apt-get install -y build-essential pkg-config libasound2-dev libx11-dev libxi-dev libxkbcommon-dev libwayland-dev libxrandr-dev libxcursor-dev libxinerama-dev
```

Na Windows użyj Rust MSVC i Visual Studio Build Tools z C++, na macOS Xcode
Command Line Tools. Na Windows zamień `python3` na `py -3` w przykładach.
Uruchomienie okna wymaga odpowiedniego [sterownika graficznego](README.md).
Testy jednostkowe i Clippy można uruchomić bez sesji graficznej.

## Codzienna praca

Z katalogu repozytorium wykonaj `python3 tools/dev.py --help`. Pomoc dla
konkretnej komendy wyświetlisz np. przez `python3 tools/dev.py smoke --help`.

| Polecenie po `python3 tools/dev.py` | Wynik |
| --- | --- |
| `status` | Katalog skryptu, gałąź, stan zmian, ostatni commit i lista kopii roboczych Git. |
| `check --quick` | `cargo fmt --check` i `cargo check --locked --all-targets` |
| `check` | Format, testy narzędzi, testy Rust i Clippy. To samo polecenie wykonuje GitHub Actions. |
| `check --fix` | Formatuje cały projekt przez `cargo fmt`, potem uruchamia pełne kontrole. |
| `lan` | Dwa okna gry, serwer dedykowany, dołączenie, pauza, śmierć, zapis i zrzuty w `target/smoke/lan-*`. |
| `play` | Gra z osobnym, trwałym katalogiem testowym `target/dev-data`. |
| `smoke hud spellbook --shot` | Dwa testy okna, każdy z własnym logiem i PNG w `target/smoke/`. |
| `bench` | Dwa pomiary CPU w release, mediany i pełny log w `target/bench.log`. |
| `package` | Natywny build release, archiwum i na obsługiwanych systemach instalator w `target/packages/`. |

Podczas edycji uruchom np. `cargo test --locked world::` lub
`cargo test --locked game::`. Przed oddaniem kodu uruchom pełne `check`.
Skrypt kończy pracę przy pierwszym błędzie. Polecenia kontroli można też
wykonać osobno.

```sh
cargo fmt --check
python3 -m unittest discover -s tools
cargo test --locked --quiet
cargo clippy --locked --all-targets -- -D warnings
```

Dla zmian w samych dokumentach wystarczy sprawdzenie odnośników przez testy
Pythona i `git diff --check`. Testy narzędzi kontrolują też nazwy scen i ścieżki zasobów
zapisane wprost w Rust. Ścieżki składane w czasie działania sprawdź w grze.

## Gdzie wprowadzić zmianę

Ścieżki poniżej są względem katalogu repozytorium. Plik `src/main.rs`
rejestruje zasoby, kamery i kolejność systemów Bevy. Fazy `Update` to kolejno
`Input` → `Gameplay` → `State` → `Presentation` → `Diagnostics`.
`menu::input` obsługuje wejście przed symulacją. `client::update` przekazuje
polecenia do [serwera](docs/lan.md) lub odbiera stan z LAN. U gospodarza
`game::server::drive` wykonuje krok serwera, a `client::receive_local` odbiera
wynik przez `LocalLink`. `game::playing`
steruje eksploracją lokalnej mapy. Stan kursora decyduje o wejściu gracza.
O zatrzymaniu symulacji decyduje serwer w `Server::tick` na podstawie
`Menu::requests_pause`, trybu serwera i aktualnego składu sesji.
`game::manage` obsługuje wejście do świata, zapis i wyjście. Widoki odczytują wynik.

| Obszar | Pliki w `src/` |
| --- | --- |
| Obsługa klienta i innych graczy | `client.rs`, `client/avatars.rs` |
| Wykrywanie i transport | `network.rs`, `network/discovery.rs` |
| Serwer, protokół, akcje z plecaka | `game/server.rs`, `game/server/`, `game/inventory.rs` |
| Tryb bez okna i blokada zapisu | `game/server/dedicated.rs`, `game/server/storage.rs`, `library.rs` |
| Obrażenia, odrodzenie i ruch kamery | `fx.rs`, `fx/`, `menu/death.rs`, `impact.rs`, `player.rs`, `view.rs` |
| Czasy CPU i GPU, jakość adaptacyjna | `performance.rs`, `performance/gpu.rs`, `graphics.rs`, `streaming/occlusion.rs` |
| Stan sesji, statystyki, narzędzia | `game.rs`, `game/progression.rs`, `game/training.rs`, `game/gear.rs`, `game/tests.rs` |
| Sytość, pragnienie, regeneracja, picie | `game/needs.rs`, `world/water.rs`, `../assets/data/survival.ron` |
| Format świata, walidacja, kopie | `game/save.rs` |
| Lista światów, nazwy plików i kosz | `library.rs`, `menu/worlds.rs` |
| Katalogi zasobów i danych | `paths.rs` |
| Bloki, generowanie, edycja i granice | `world.rs`, `world/trees.rs`, `world/windfall.rs`, `world/tests.rs` |
| Rzeźba terenu, jaskinie i siatki | `world/relief.rs`, `world/caves.rs`, `world/mesh.rs` |
| Biomy, roślinność, woda i pływanie | `world/biomes.rs`, `world/trees.rs`, `world/water.rs`, `player.rs` |
| Siatki terenu i wody, oświetlenie wierzchołków, zadania | `world/mesh.rs`, `streaming.rs` |
| Ruch, interakcje, walka i uprawy | `player.rs`, `interaction.rs`, `life.rs` |
| Dzika fauna, polowanie i animacje | `life/wildlife.rs`, `life/wildlife/navigation.rs`, `life/wildlife/pursuit.rs`, `life/wildlife/hunting.rs`, `avatar/wildlife.rs`, `../assets/data/wildlife.ron` |
| Magia i zaklęcia | `magic.rs`, `magic/wheel.rs`, `magic/tests.rs` |
| Plecak, receptury, przedmioty na ziemi | `pack.rs`, `loot.rs`, `menu/inventory.rs`, `menu/inventory/sidebar.rs`, `menu/inventory/tooltip.rs`, `menu/inventory/workshop.rs`, `menu/inventory/fire.rs`, `menu/inventory/training.rs` |
| Nawigacja i wspólne widżety | `menu.rs` |
| Wejście, zdarzenia i odświeżanie menu | `menu/input.rs`, `menu/render.rs`, `menu/widgets.rs` |
| Widoki ustawień i tworzenia świata | `menu/settings.rs` |
| Grafika, sterowanie, wygląd postaci | `graphics.rs`, `controls.rs`, `avatar.rs`, `avatar/head.rs`, `avatar/surface.rs`, `menu/editor.rs` |
| HUD, mapa, F3, HP/MP, podpowiedzi | `hud.rs`, `nameplates.rs`, `vitals.rs`, `minimap.rs`, `target.rs` |
| Dane RON i ograniczenia odczytu | `data.rs`, `paths.rs`, [definicje gry](docs/game-data.md) |
| Kalendarz, pory roku i wzrost roślin | `lighting/calendar.rs`, `life.rs`, `interaction.rs`, `../assets/data/seasons.ron` |
| Konfiguracja scen testowych | `smoke/startup.rs`, `smoke.rs`, `../tools/dev.py` |
| Oświetlenie, atlas, ręka, efekty trafień | `lighting.rs`, `textures.rs`, `hand.rs`, `impact.rs` |
| Muzyka w menu | `music.rs`, `../assets/audio/music/ember.mp3` |
| Język i komunikaty | `i18n.rs`, `../assets/i18n/{pl,en}.ron` |

Nie zapisuj etykiet UI w świecie ani w konfiguracji sterowania. Gra obsługuje
tylko wersję 1.0. Przy zmianie schematu sprawdź `SAVE_VERSION` w `src/library.rs` oraz `SAVE_DIR` w `tools/dev.py`.
Przetestuj odtworzenie stanu, kopie oraz odrzucanie nieobsługiwanej wersji bez
nadpisania pliku. [Schemat zapisu](docs/game-data.md#format-świata-10)
opisuje pola wspólnego świata i stan kalendarza.
Po zmianach uruchom `cargo test --locked game::` oraz
`python3 tools/dev.py smoke ranges cave bedrock --shot`.

Przy zmianach wyglądu dopisuj warianty do list `FEATURES` w `avatar/head.rs`.
Profil postaci zapisuje indeksy stylów. Sprawdź podgląd w edytorze i portret w HUD.

Nowa wartość widoczna w menu może wymagać dodania pola w `menu/render.rs::View`.
Nie odtwarzaj całego UI co klatkę. Przy zmianie języka uwzględnij `locale.is_changed()`.

## Dodawanie tekstu

1. W obu katalogach RON dodaj unikatowy klucz `obszar.znaczenie` w odpowiedniej
   sekcji. Nie zmieniaj klucza przy zmianie samego brzmienia tekstu.
2. Przekazuj pełne zdania. Parametry w `{}` muszą mieć te same nazwy i liczebność
   w obu językach, ale mogą występować w innej kolejności. Używaj liter ASCII,
   cyfr i `_`. Format liczb ustalaj w Rust. Nie tłumacz tekstu wpisanego przez gracza.
3. W systemie pobierz `Res<Locale>`, w widoku użyj `self.locale`. Przykładowe wywołania znajdziesz poniżej.

   ```rust
   let caption = locale.text("home.play");
   let progress = locale.format("world.loading", &[("world", &title)]);
   session.notify("save.saved");
   ```

   `notify` interpretuje `&'static str` jako klucz, a `String` jako gotowy tekst.
   Dla powiadomień zależnych od stanu gry preferuj `Message` z danymi i tłumaczenie
   przy wyświetlaniu. Nie używaj przetłumaczonych napisów do sterowania logiką.
4. Uruchom `cargo test --locked i18n` i obejrzyj widok w obu językach. Plik na
   dysku nadpisuje wpisy wbudowane w program. Wadliwy plik nie zastępuje katalogu.
   Puste lub niezgodne parametrami wpisy zachowują domyślną treść danego języka.

Nowy język wymaga pliku RON, wariantu `Language` i przypisania pliku w `i18n.rs`,
przycisku w `Style::language` oraz rozszerzenia testów porównujących katalogi.

## Okno i pomiary

`play` i `smoke` ustawiają własny `EMBERVALE_DATA` dla procesu gry.
Dodaj `--release` do pomiarów lub dłuższej sesji. Aby sprawdzić trwałość ustawień,
uruchom `play` dwa razy. Do testów wczytywania używaj kopii światów. Katalog
`target/` znika przy `cargo clean`, więc przechowuj w nim tylko dane robocze.

`smoke` bez argumentów sprawdza widok stały. Możesz podać kilka nazw scen,
np. `hud training portrait spellbook` dla interfejsu, `grove sun stream`
dla terenu lub `lake meadow panorama map dive` dla biomów i wody. Każda uruchamia się oddzielnie. Opcja `--graphics graphics.ron`
kopiuje ustawienia do katalogu testu. `--shot` zapisuje `view.png`, a
`--profiler` włącza diagnostykę renderowania. Sprawdź obraz i log, szczególnie
po zmianach WGSL. Test okna nie sprawdza ręcznego sterowania.

Zobacz [ustawienia renderera](docs/graphics.md) i [metody pomiarów](docs/wydajnosc.md).

## Generowanie PNG

Tylko generatory potrzebują Pillow. Poniższy przykład działa na Linuksie i macOS z modułem `venv`.

```sh
python3 -m venv .venv
.venv/bin/python -m pip install "Pillow>=9.1"
.venv/bin/python tools/generate.py all
```

Na Windows interpretator środowiska to `.venv\Scripts\python.exe`.
Jeśli Pillow jest już dostępne, wystarczy `python3 tools/generate.py all`.
Skrypt porównuje piksele z [zasobami gry](docs/zasoby.md). Wyniki trafiają do
nowego katalogu `target/generated-*`. Zmiany w `assets/` wymagają jawnego
`--apply`, np. `python3 tools/generate.py ui --apply`.

- `textures` wykonuje po kolei `art.py`, `woodland.py`, `items.py`, `field_items.py`, `characters.py` i `features.py`.
  Ostatnie etapy zastępują część wcześniejszych grafik.
- `biomes` uruchamia `biomes.py`, który generuje rośliny, owoce i podłoże, oraz `coats.py` z teksturami fauny.
- `ui` uruchamia `ui_icons.py`, `ui_skin.py` i `hud_icons.py`. Osobna grupa `logo`
  uruchamia `logo.py`.
- `all` łączy wszystkie grupy. Generatory obejmują tylko część zasobów.

**Uwaga** — skrypty pojedynczych generatorów uruchomione bezpośrednio zapisują
do `assets/`. Przed zastosowaniem wyników sprawdź różnice i zabezpiecz ręczne poprawki.

## Paczki lokalne

`python3 tools/dev.py package` buduje wersję release i wywołuje `tools/package.py`.
Numer wersji pochodzi z `Cargo.toml`. Zmieniając go, zaktualizuj również `Cargo.lock`.
Do archiwum trafiają program, zasoby oraz dokumentacja. Dane gracza zostają poza paczką.

- Debian i Ubuntu wymagają `dpkg-dev`, `binutils` i `desktop-file-utils`. Powstaje
  archiwum tar.gz i paczka DEB. Skrypt rozpakowuje DEB i porównuje zasoby.
- Windows x64 wymaga Inno Setup 6.3+ z polskim tłumaczeniem. Umieść `ISCC.exe`
  w PATH lub standardowym katalogu. Powstaje ZIP i instalator EXE.
- Na macOS powstaje archiwum tar.gz.

Workflow `.github/workflows/desktop.yml` uruchamia kontrole programistyczne.
Nie publikuje paczek.
