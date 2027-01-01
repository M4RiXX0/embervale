# Serwer gry i połączenia LAN

[Instrukcja dla graczy](rozgrywka.md#multiplayer-w-sieci-lokalnej) ·
[Format świata](game-data.md#zgodność-świata-v18)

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
korzysta z tych samych danych bez serializacji dużej mapy. Ze względu na
strukturę v18 uprawy i łupy pozostają w głównym `Stats`. Metoda `exchange_shared`
na czas kroku gościa przekazuje mu wspólne kolekcje, w tym faunę, skrzynie
i paleniska. Do profilu trafia tylko osobisty stan po ich zwróceniu.

## Wykrywanie i protokół

Prywatny świat działa bez gniazd. Po udostępnieniu `network::discovery`
rezerwuje pierwszy wolny port z zakresu 42740–42743 wspólny dla UDP i TCP.
Przeglądarka wysyła zapytanie rozgłoszeniowe co sekundę. Odpowiedź zawiera
nazwę i identyfikator uruchomienia. Adres pochodzi z datagramu. Wpisy bez
odpowiedzi wygasają po czterech sekundach. Zamknięcie udostępniania usuwa
nasłuch i połączenia także wtedy, gdy klient ma jeszcze wpis w pamięci.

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
Klient od razu obraca kamerę i po aktualizacji odtwarza ruch myszy nieuwzględniony
jeszcze przez serwer. Pozostałe postacie poruszają się z interpolacją.

## Granice obecnej implementacji

To rozwiązanie do zaufanej sieci lokalnej. Identyfikator profilu nie jest
dowodem tożsamości. Brakuje szyfrowania, kont, zgodności różnych zestawów
danych gry i mechanizmu przejmowania sesji po wyjściu gospodarza.
Protokół zależy od kolejności akcji w `controls::ACTIONS` i typów Serde.
Przy niezgodnej zmianie trzeba zmienić wersję protokołu i znaczniki wykrywania.

Serwer nadal korzysta z czasu klatki gospodarza. Niezależny proces wymagałby
własnego zegara i przechowywania buforów `Frame` między krokami oraz oddzielenia
aktualizacji świata od pierwszej postaci. Przy większych światach warto dzielić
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
Zrzuty i logi znajdują się w `target/smoke/lan-*`.
