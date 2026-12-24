# Praca nad Embervale

Przed dodaniem lub zmianą mechaniki przeczytaj [DESIGN.md](DESIGN.md).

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
| Magia i zaklęcia | `magic.rs`, `magic/tests.rs` |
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

## Wydajność

Pomiary świata, siatek i renderowania opisuje [docs/wydajnosc.md](docs/wydajnosc.md).
