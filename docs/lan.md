# Serwer gry i połączenia LAN

[Instrukcja dla graczy](rozgrywka.md#multiplayer-w-sieci-lokalnej) ·
[Format świata](game-data.md#format-świata-10)

## Przebieg klatki

1. W fazie `Input` klient odczytuje urządzenia, menu, mapę i koło zaklęć.
   `client::Devices` mapuje własne przypisania klawiszy na akcje. Przenoszenie
   przedmiotu w menu przewiduje stan kursora. Serwer ponownie sprawdza aktualny
   cel, zasięg, wyposażenie, recepturę i zawartość skrzyni w chwili wykonania.
2. W fazie `Gameplay` klient lokalny przekazuje `Input` do bufora `LocalLink`.
   Klient zdalny wysyła ten sam typ przez TCP. System `game::server::drive`
   obsługuje serwer, który jest osobnym zasobem Bevy tylko u gospodarza.
   W obu przypadkach `Pawn` uruchamia harmonogram Bevy bez okna, GPU i systemów
   interfejsu. Każda postać ma osobne liczniki, stan celowania i ruchu.
3. Serwer aktualizuje słońce, populację, uprawy, paleniska, drzewa i fizykę
   łupów raz na klatkę. Rozpatruje akcje gospodarza, następnie gości w kolejności
   połączeń. Gdy dwie osoby próbują zabrać ten sam stos, druga widzi skutek
   pierwszej operacji. Pozycje innych postaci ograniczają budowanie i wzrost drzew.
4. `client::receive_local` odbiera wynik z `LocalLink`. Oba rodzaje połączeń
   przekazują do UI ten sam `PlayerView`. W fazie `State` system `game::manage`
   uruchamia i zatrzymuje serwer oraz przekazuje żądania zapisu do
   `Server::checkpoint`. Zdalny klient nie otwiera pliku świata.
   W fazie `Presentation` klient tworzy siatki, modele postaci, efekty i UI.

Serwer osadzony działa w procesie gospodarza. `Frame` udostępnia mu na czas
kroku wyłączny dostęp do buforów świata i postaci lokalnej. Po kroku prezentacja
korzysta z tych samych danych bez serializacji dużej mapy. Uprawy i łupy pozostają w głównym `Stats`. Metoda `exchange_shared`
na czas kroku gościa przekazuje mu wspólne kolekcje, w tym faunę, skrzynie
i paleniska. Do profilu trafia tylko osobisty stan po ich zwróceniu.

`LocalLink.pause` pochodzi od gospodarza. Serwer po przyjęciu nowych połączeń
i sprawdzeniu rozłączeń ustala `Session.paused`. Otwarty plecak lub mapa
wyłącza sterowanie ruchem, ale serwer przetwarza polecenia z menu, grawitację,
walkę, potrzeby i zapis automatyczny. Przy śmierci serwer wyłącza ciało
gracza. Odrzuca bieżące akcje i sprawdza miejsce powrotu ponownie, gdy
otrzyma `Input.respawn`. Zapis 1.0 zawiera postać przygotowaną do powrotu.
Ekran śmierci i krótka ochrona przed kolejną szarżą dotyczą bieżącej sesji.

## Serwer dedykowany

1. Utwórz świat lub wczytaj istniejący. Włącz udostępnianie LAN i wybierz
   **Zapisz i wróć do menu**.
2. W katalogu projektu uruchom poniższe polecenie z nazwą lub numerem świata.
   Numer znajdziesz po `world-` w nazwie pliku w `saves-v1.0`. Argument złożony
   z cyfr oznacza numer. Serwer korzysta z tego samego katalogu danych co gra.
   Możesz wskazać inny przez `EMBERVALE_DATA`.

   ```sh
   cargo run --locked --release -- --dedicated "Górska dolina"
   # albo po zbudowaniu
   target/release/embervale --dedicated 1
   ```

3. Gracze otwierają **Multiplayer · LAN**. Każdy dołącza ze swoim profilem
   LAN, również właściciel grający z tego samego komputera. Lokalna postać
   właściciela z gry solo pozostaje zapisana poza sesją.
4. W konsoli serwera `save` zapisuje stan, a `stop` lub Ctrl+C zapisuje go
   i zamyka proces. Przy nieudanym zapisie końcowym serwer pracuje dalej,
   żeby można było usunąć przyczynę błędu i ponowić `stop`. Samo zamknięcie
   wejścia konsoli pozostawia serwer uruchomiony.

Serwer startuje bez okna, GPU i dźwięku. Obsługuje maksymalnie siedem
połączeń graczy. Pętla symulacji ma własny zegar 30 Hz. Bez graczy fauna
pozostaje w spoczynku, a czas świata, uprawy i paleniska nadal się zmieniają.
Zapisy automatyczne odbywają się co 30 sekund symulacji.
Świat musi być udostępniony i poza koszem. Blokada systemowa na
`world-<numer>.lock` chroni przed równoległym otwarciem i przeniesieniem
zapisu. Pusty plik może pozostać na dysku po wyjściu. System zwalnia
blokadę wraz z zamknięciem procesu.

## Wykrywanie i protokół

Prywatny świat działa bez gniazd. Po udostępnieniu `network::discovery`
rezerwuje pierwszy wolny port z zakresu 42740–42743 wspólny dla UDP i TCP.
Przeglądarka wysyła zapytanie rozgłoszeniowe co sekundę. Odpowiedź zawiera
nazwę i identyfikator uruchomienia. Adres pochodzi z datagramu. Wpisy bez
odpowiedzi wygasają po czterech sekundach. Zamknięcie udostępniania usuwa
nasłuch i połączenia także wtedy, gdy klient ma jeszcze wpis w pamięci.

Wersja protokołu LAN to 5. Serwer synchronizuje dzień i czas od północy. Zaktualizuj klientów i serwer razem.
`network::Link` przesyła RON z czterobajtową długością w kolejności sieciowej.
Pierwsza wiadomość `Hello` podaje wersję protokołu, identyfikator uruchomienia,
identyfikator profilu, język i wygląd. Serwer nadaje odrębny identyfikator
widoczny dla innych postaci. Dalej klient wysyła wyłącznie polecenia.
Limit wiadomości klienta wynosi 8 KiB, a stanu serwera 64 MiB. Odczyt i zapis
są nieblokujące. Łączenie z limitem trzech sekund odbywa się w osobnym wątku.

Pierwszy stan zawiera ziarno, generator, parametry i zmienione kolumny świata.
Późniejsze aktualizacje, do 20 razy na sekundę, zastępują zmienione kolumny,
także puste. Klient unieważnia odpowiednie siatki i minimapę. W razie zaległości
serwer pomija pośrednie stany i pamięta dla każdego gościa współrzędne kolumn
zmienionych od poprzedniej wysyłki. Kiedy łącze jest gotowe, wysyła ich
najnowszą zawartość, także po usunięciu ostatniej zmiany. Stan dynamiczny obejmuje
m.in. graczy, populację, czas, łupy, paleniska i pobliskie skrzynie.
Dla wielu gości serwer koduje i wysyła gotowe aktualizacje w równoległych
zadaniach Bevy. Obrażenia trafiają do poszkodowanego. Pozostali widzą zniknięcie
postaci po śmierci i świetlny krąg przy powrocie.
Klient od razu obraca kamerę i po aktualizacji odtwarza ruch myszy nieuwzględniony
jeszcze przez serwer. Pozostałe postacie poruszają się z interpolacją.

## Granice obecnej implementacji

To rozwiązanie do zaufanej sieci lokalnej. Identyfikator profilu nie jest
dowodem tożsamości. Brakuje szyfrowania, kont, zgodności różnych zestawów
danych gry i mechanizmu przejmowania sesji po wyjściu gospodarza.
Protokół zależy od kolejności akcji w `controls::ACTIONS` i typów Serde.
Przy niezgodnej zmianie trzeba zmienić wersję protokołu i znaczniki wykrywania.

Serwer osadzony nadal korzysta z czasu klatki gospodarza.
Przy większych światach warto dzielić
stan początkowy na regiony. Przed wystawieniem serwera poza LAN potrzebne są
uwierzytelnianie, bezpieczny transport i ograniczenie ruchu.

## Weryfikacja

```sh
cargo test --locked game::server
cargo test --locked lan_discovery_join_edit_rejoin_and_revoke -- --ignored
python3 tools/dev.py lan
```

Pierwszy zestaw działa bez sieci. Drugi otwiera rzeczywiste gniazda, wymaga
interfejsu LAN i sprawdza także ponowne dołączenie oraz cofnięcie dostępu.
Trzeci uruchamia dwa okna debug z osobnymi katalogami danych. Wybiera
udostępnianie w menu tworzenia świata, wyszukuje sesję o unikatowej nazwie
i sprawdza zmianę aktywnego slotu u gościa. Następnie gospodarz wyłącza
udostępnianie w menu gry. Test sprawdza rozłączenie gościa, zapis wyłącznie
u gospodarza i powrót do prywatnego świata z zachowanym profilem gościa.
Sprawdza też upływ czasu w plecaku, śmierć i odrodzenie przyciskiem,
odrzucenie prywatnego świata przez tryb dedykowany oraz sesję jednego
klienta na osobnym serwerze z udostępnioną kopią zapisu testowego.
Zrzuty i logi znajdują się w `target/smoke/lan-*`.
