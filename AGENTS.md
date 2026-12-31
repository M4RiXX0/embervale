# Praca agenta nad Embervale

Embervale to jednoosobowa gra w Rust 2024 z Bevy 0.17.3. Rozmawiaj z autorem
po polsku, o ile nie poprosi inaczej. Nazwy i komentarze w kodzie zwykle są
angielskie. Teksty gracza mają dwie wersje językowe.

## Zanim zaczniesz

- Pracuj w katalogu ~/Dokumenty/embervale
- Uruchom `python3 tools/dev.py status`. Sprawdź katalog, gałąź, ostatni
  commit i listę kopii roboczych. Jeśli użytkownik wskazał konkretną ścieżkę,
  zweryfikuj ją przed edycją. Gdy skryptu brakuje, użyj `git worktree list`
  i `git status --short --branch`.
- Sprawdź różnice w plikach, których dotyczy zadanie.
  Zachowaj zastane zmiany, także nowe pliki bez śledzenia.
- [CONTRIBUTING.md](CONTRIBUTING.md) zawiera mapę modułów i zależności systemowe.
  Wybierz potrzebne sekcje. [Przewodnik](docs/rozgrywka.md) opisuje obecną grę.
  Przed zmianą mechanik przeczytaj [DESIGN.md](DESIGN.md).
- Nie edytuj zapisów gracza ani lokalnych ustawień przy testowaniu. Wersja
  uruchomiona przez zwykłe `cargo run` może zapisywać dane w katalogu projektu.

## Najkrótsza ścieżka weryfikacji

Polecenia wykonuj w katalogu z `Cargo.toml`. Na Windows użyj `py -3` zamiast `python3`.

| Kiedy | Polecenie |
| --- | --- |
| W trakcie edycji Rust | `python3 tools/dev.py check --quick` |
| Jeden obszar, np. zapisy i statystyki | `cargo test --locked game::` |
| Przed oddaniem zmian w kodzie | `python3 tools/dev.py check` (jak CI) |
| Wyłącznie dokumentacja lub narzędzia | `python3 -m unittest discover -s tools` |
| HUD, menu postaci lub magia | `python3 tools/dev.py smoke hud portrait spellbook --shot` |
| Biomy, woda, mapa | `python3 tools/dev.py smoke lake dive map --shot` |
| Ręczna gra z oddzielnymi zapisami | `python3 tools/dev.py play` |
| Zmiana wydajności świata lub siatek | `python3 tools/dev.py bench` |

`check` nie formatuje plików. `check --fix` uruchamia najpierw `cargo fmt` dla
całego projektu. Do ręcznego sprawdzania ustawień kolejne uruchomienia `play`
korzystają z tego samego `target/dev-data`. Każde ujęcie `smoke` ma oddzielny
katalog w `target/smoke`. Wymaga sesji graficznej i GPU. Oceń zrzut po zmianie
wyglądu. Jeśli nie można uruchomić okna, podaj, czego nie zweryfikowano.

## Zasady przy zmianach

- Rejestruj systemy w odpowiedniej fazie `FramePhase` w `src/main.rs`. Uwzględnij
  pauzę, menu i `game::playing`. Przy zmianie UI sprawdź pamięć poprzedniego
  widoku w `src/menu/render.rs` oraz zmianę języka.
- Nowe teksty dodaj do obu `assets/i18n/{pl,en}.ron` z tymi samymi parametrami.
  Testuj przez `cargo test --locked i18n`. W zapisie przechowuj identyfikatory.
- [Definicje RON](docs/game-data.md) trzymają dane balansu. Zachowanie i walidacja
  są w Rust. Sprawdź wpływ zmiany limitów na istniejące światy.
- Zapis v18 odrzuca inne wersje. Sprawdź razem `src/game/save.rs`, `src/library.rs`
  i testy w `src/game/tests.rs`. Testuj odczyt po zapisie oraz odrzucanie
  uszkodzonych danych na kopiach lub w katalogu tymczasowym. Starszy zapis v18
  bez pola `biomes` musi zachować stary generator. Test regresji uruchom przez
  `cargo test --locked old_world_without_biome_fields`.
- Po zmianie terenu sprawdź `src/world/biomes.rs`, `src/world/water.rs` i
  `src/minimap.rs`. Aktualizuj siatki terenu i wody razem. Przy dodawaniu
  kafelka sprawdź zgodność `Tile`, `FILES`, `COUNT` oraz progu w
  `assets/shaders/terrain_depth.wgsl`.
- Nowe warianty wyglądu w `src/avatar/head.rs` dopisuj na końcu list
  `FEATURES`. Profil postaci przechowuje indeksy.
- Po zmianie [generatorów PNG](docs/zasoby.md) uruchom `python3 tools/generate.py all`.
  `--apply` nadpisuje również ręcznie poprawione obrazy. Dla shaderów i streamingu zobacz [pomiary](docs/wydajnosc.md).
- Zachowaj `Cargo.lock` i używaj `--locked` przy zwykłej pracy. Zmieniaj zależności
  tylko w zakresie zadania. Nie dodawaj do repozytorium logów, paczek ani zrzutów.

Na koniec sprawdź `git diff --check` i `git status --short`. Zaktualizuj właściwy
dokument, jeśli zmieniły się polecenia, format danych lub zachowanie gry.
Podaj wykonane kontrole, wynik i ograniczenia.
