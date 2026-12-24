# Praca nad Embervale

## Gdzie wprowadzić zmianę

Ścieżki poniżej są względem katalogu repozytorium. Zacznij od `src/main.rs`:
rejestruje zasoby, kamery i kolejność systemów Bevy. `menu::input` obsługuje
wejście przed symulacją. Systemy rozgrywki działają pod warunkiem `game::playing`;
`game::manage` obsługuje wejście do świata, zapis i wyjście. Widoki odczytują wynik.

| Obszar | Pliki w `src/` |
| --- | --- |
| Stan sesji, statystyki, narzędzia | `game.rs`, `game/progression.rs`, `game/gear.rs`, `game/tests.rs` |
| Format świata, walidacja, kopie, migracje | `game/save.rs` |
| Lista światów, nazwy plików i kosz | `library.rs`, `menu/worlds.rs` |
| Katalogi zasobów i danych | `paths.rs` |
| Bloki, generowanie, edycja i granice | `world.rs`, `world/tests.rs` |
| Siatki terenu, oświetlenie wierzchołków, zadania | `world/mesh.rs`, `streaming.rs` |
| Ruch, interakcje, walka i uprawy | `player.rs`, `interaction.rs`, `life.rs` |
| Plecak, receptury, przedmioty na ziemi | `pack.rs`, `loot.rs`, `menu/inventory.rs`, `menu/inventory/sidebar.rs` |
| Nawigacja i wspólne widżety | `menu.rs` |
| Wejście, zdarzenia i odświeżanie menu | `menu/input.rs`, `menu/render.rs` |
| Widoki ustawień i tworzenia świata | `menu/settings.rs` |
| Grafika, sterowanie, wygląd postaci | `graphics.rs`, `controls.rs`, `avatar.rs`, `menu/editor.rs` |
| Celownik, F3, HP/MP, podpowiedzi | `hud.rs`, `nameplates.rs`, `vitals.rs`, `target.rs` |
| Język i komunikaty | `i18n.rs`, `../assets/i18n/{pl,en}.ron` |

Nie zapisuj etykiet UI w świecie ani w konfiguracji sterowania. Zmieniając dane
zapisu, sprawdź migrację ze starego formatu, walidację i odtworzenie po zapisie.
Nowa wartość widoczna w menu może wymagać dodania pola w `menu/render.rs::View`.
Nie odtwarzaj całego UI co klatkę. Przy zmianie języka uwzględnij `locale.is_changed()`.

## Dodawanie tekstu

1. W obu katalogach RON dodaj unikatowy klucz `obszar.znaczenie` w odpowiedniej
   sekcji. Nie zmieniaj klucza przy zmianie samego brzmienia tekstu.
2. Przekazuj pełne zdania. Parametry w `{}` muszą mieć te same nazwy i liczebność
   w obu językach, ale mogą występować w innej kolejności. Używaj liter ASCII,
   cyfr i `_`. Format liczb ustalaj w Rust. Nie tłumacz tekstu wpisanego przez gracza.
3. W systemie pobierz `Res<Locale>`, w widoku użyj `self.locale`. Przykłady:

   ```rust
   let caption = locale.text("home.continue");
   let progress = locale.format("world.loading", &[("world", &title)]);
   session.notify("save.saved");
   ```

   `notify` interpretuje `&'static str` jako klucz, a `String` jako gotowy tekst.
   Dla powiadomień zależnych od stanu gry preferuj `Message` z danymi i tłumaczenie
   przy wyświetlaniu. Nie używaj przetłumaczonych napisów do sterowania logiką.
4. Uruchom `cargo test --locked i18n` i obejrzyj widok w obu językach. Plik na
   dysku nadpisuje wpisy wbudowane w program. Wadliwy plik nie zastępuje katalogu;
   puste lub niezgodne parametrami wpisy zachowują domyślną treść danego języka.

Nowy język wymaga pliku RON, wariantu `Language` i przypisania pliku w `i18n.rs`,
przycisku w `Style::language` oraz rozszerzenia testów porównujących katalogi.

## Kontrola przed oddaniem zmian

```sh
cargo fmt --check
cargo check --locked
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo build --locked --release
```

Do prób graficznych na Linuksie użyj osobnych danych, np.:

```sh
test_dir=$(mktemp -d)
EMBERVALE_DATA="$test_dir" cargo run --locked --release
```

Uruchom drugi raz z tym samym katalogiem, aby sprawdzić trwałość ustawień.
Do testów migracji kopiuj zapisy, nie uruchamiaj testów na oryginałach.

## Pomiar odczytów świata

`cargo test --locked --release local_read_benchmark -- --ignored --nocapture`
wykonuje pięć serii po 320 000 odczytów. Wiersze `local_reads` zawierają liczbę
niepustych bloków i czas w mikrosekundach. Porównuj mediany przy takim samym wyniku,
bez równoległej kompilacji. To pomiar CPU, nie FPS. Pamięć podręczna dotyczy
wyłącznie naturalnych kolumn; zmiany gracza zawsze mają pierwszeństwo.

## Pomiar siatek terenu

`cargo test --locked --release compare_sizes -- --ignored --nocapture`
porównuje ten sam obszar 128 × 128 dla trzech ziaren i dwóch rozmiarów chunka.
Porównuj mediany `full16_us` i `edit16_us` dla używanego w grze rozmiaru 16.
Liczba wierzchołków nie obejmuje indeksów ani pamięci atlasu. FPS sprawdzaj
osobno, z tym samym widokiem, rozdzielczością, profilem i zasięgiem cieni.

## Pomiar renderowania

Po kompilacji release skopiuj `graphics.ron` do osobnego `test_dir` i uruchom:

```sh
EMBERVALE_DATA="$test_dir" target/release/embervale --smoke-test --fixed-view
```

Opcjonalnie `BLOCKCRAFT_SCREENSHOT="$test_dir/view.png"` wymusza stałą kamerę
i zleca zrzut po pomiarze. Sprawdź, czy obie liczby w `meshes`
są równe i czy nie ma błędów kompilacji WGSL. Porównuj naprzemiennie obie wersje
z tym samym profilem. `Frame ms` podaje medianę, p95 i maksimum ze 120 odstępów
między aktualizacjami, a nie czas pracy samego GPU. `Over 60 FPS budget` liczy
odstępy dłuższe niż 1000/60 ms; nie mierzy czasu prezentacji na monitorze.
`Mesh buffers` to suma bajtów wierzchołków i indeksów unikalnych siatek, nie VRAM.
Przy testach generatora v12 używaj nowego katalogu `saves-v12`. Nie przenoś do niego
starych edycji terenu. Przy testach LOD sprawdzaj obie strony szwu: najbliższa kopia
decyduje o szczegółach, z progami 7 i 9 chunków liczonymi między krawędziami.
Atlas musi zachować podzielność szerokości pojedynczego pola przez 16 (pięć poziomów).
Po dodaniu lokalnych świateł, sond, innej mgły lub zmianie parametrów materiału
sprawdź też założenia shadera `assets/terrain.wgsl` względem `StandardMaterial`.
`assets/terrain_depth.wgsl` obsługuje przebieg głębi i cienie chunków: zakłada
białą bazę, nieprzekształcone UV atlasu i próg alfa 0,5 jak w przebiegu koloru.
Po zmianie materiału lub dodaniu prepassu normalnych albo wektorów ruchu
zaktualizuj również ten shader. Porównaj cienie gałązek w `--fixed-view --grove-view`
oraz krajobraz w `--fixed-view` dla obu wartości `light_fx` z włączonymi cieniami.

Dodaj `--profile-render` do `--smoke-test`, aby zebrać diagnostykę przebiegów Bevy
(`elapsed_cpu`, a na obsługiwanym GPU również `elapsed_gpu`, w ms). Nie sumuj
nakładających się przebiegów. Do porównania FPS wyłącz profiler. `camera chunks`
liczy instancje terenu z listy `VisibleEntities` głównej kamery, nie wywołania GPU.
Warianty stałego ujęcia: `--grove-view`, `--sun-view`. Sprawdź obie wartości
`light_fx` w testowym katalogu. Po `tools/art.py` uruchom `python3 tools/woodland.py`
(Pillow), aby odtworzyć paletę lasu, gałązki i mapę gęstości chmur.
