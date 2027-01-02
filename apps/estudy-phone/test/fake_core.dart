import 'dart:io';
import 'dart:typed_data';

import 'package:estudy_phone/src/bridge/api.dart';
import 'package:estudy_phone/src/bridge/api/cloud.dart';
import 'package:estudy_phone/src/bridge/api/garden.dart';
import 'package:estudy_phone/src/bridge/api/library.dart';
import 'package:estudy_phone/src/bridge/api/medals.dart';
import 'package:estudy_phone/src/bridge/api/profile.dart';
import 'package:estudy_phone/src/bridge/api/shop.dart';
import 'package:estudy_phone/src/bridge/api/sound.dart';
import 'package:estudy_phone/src/bridge/api/studies.dart';
import 'package:estudy_phone/src/shared/device.dart';

/// Desenhos tirados do núcleo de verdade, para as telas de teste não precisarem dele.
String _art(String name) => File('test/art/$name.svg').readAsStringSync();

/// Núcleo de mentira: guarda em memória e registra o que as telas pediram.
class FakeCore implements Core {
  TodayView day = const TodayView(events: [], overdue: [], tasks: [], habits: [], focusMinutes: 0);
  List<TaskItem> tasks = [];
  List<HabitItem> week = [];
  FocusView? running;
  FocusResult? result = const FocusResult(minutes: 25, coins: 5);
  Failure? failure;
  final calls = <String>[];

  StudiesView desk = StudiesView(
    subjects: const [],
    cards: const [],
    reviews: const [],
    week: Uint32List(7),
    todayIndex: 2,
  );
  GardenPage bed = GardenPage(
    scene: '',
    weekPlants: 0,
    plants: 0,
    minutes: 0,
    streak: 0,
    week: Uint32List(7),
    todayIndex: 2,
    seed: 'margarida',
    seeds: [_seeds.first],
  );
  List<AgendaDay> days = [];
  ShelfView books = const ShelfView(reading: [], waiting: [], finished: 0, goal: 0);
  List<NoteItem> notebook = [];
  MoneyView month = const MoneyView(income: 0, out: 0, free: 0, spending: [], dues: [], recent: []);
  List<CopyItem> kept = [];

  /// Nome do arquivo na nuvem; nulo é sem vínculo.
  String? cloudName;
  CloudPackage? outgoing;
  bool newsChange = false;

  T _answer<T>(String call, T Function() value) {
    calls.add(call);
    if (failure case final failure?) throw failure;
    return value();
  }

  @override
  Future<TodayView> today({required int now}) async => _answer('today', () => day);

  @override
  Future<List<TaskItem>> openTasks({required int now}) async => _answer('openTasks', () => tasks);

  @override
  Future<List<HabitItem>> habits({required int now}) async => _answer('habits', () => week);

  @override
  Future<int?> addTask({required String title, int? inDays, required int now}) async =>
      _answer('addTask $title $inDays', () {
        final days = title.endsWith('amanhã') ? 1 : inDays;
        tasks = [
          ...tasks,
          TaskItem(id: '${tasks.length}', title: title, done: false, daysFromToday: days),
        ];
        return days;
      });

  @override
  Future<void> setTaskDone({required String id, required bool done, required int now}) async =>
      _answer('setTaskDone $id $done', () {
        if (done) tasks = [...tasks.where((task) => task.id != id)];
      });

  @override
  Future<void> addHabit({
    required String title,
    required int weeklyGoal,
    required int colorIndex,
    required int now,
  }) async => _answer('addHabit $title $weeklyGoal $colorIndex', () {});

  @override
  Future<void> markHabit({required String id, required bool done, required int now}) async =>
      _answer('markHabit $id $done', () {});

  @override
  Future<FocusView?> focus({required int now}) async => _answer('focus', () => running);

  @override
  Future<FocusView> startFocus({
    required int minutes,
    String? taskId,
    String? subjectId,
    required int now,
  }) async => _answer(
    'startFocus $minutes ${taskId ?? subjectId}',
    () => running = block(minutes * 60, planned: minutes),
  );

  @override
  Future<void> pauseFocus({required int now}) async =>
      _answer('pauseFocus', () => running = block(running!.remainingSeconds, paused: true));

  @override
  Future<void> resumeFocus({required int now}) async =>
      _answer('resumeFocus', () => running = block(running!.remainingSeconds));

  @override
  Future<FocusResult?> finishFocus({required int now}) async => _answer('finishFocus', () {
    running = null;
    return result;
  });

  @override
  Future<StudiesView> studies({required int now}) async => _answer('studies', () => desk);

  @override
  Future<void> addSubject({required String name, required int now}) async =>
      _answer('addSubject $name', () {});

  @override
  Future<void> addCard({
    required String subject,
    required String front,
    required String back,
    required int now,
  }) async => _answer('addCard $subject $front $back', () {});

  @override
  Future<void> addReview({
    required String subject,
    required String topic,
    required int inDays,
    required int now,
  }) async => _answer('addReview $subject $topic $inDays', () {});

  @override
  Future<void> rateCard({required String id, required Recall recall, required int now}) async =>
      _answer('rateCard $id ${recall.name}', () {
        desk = StudiesView(
          subjects: desk.subjects,
          cards: [...desk.cards.where((card) => card.id != id)],
          reviews: desk.reviews,
          week: desk.week,
          todayIndex: desk.todayIndex,
        );
      });

  @override
  Future<void> rateReview({required String id, required Recall recall, required int now}) async =>
      _answer('rateReview $id ${recall.name}', () {});

  @override
  Future<GardenPage> garden({
    required double width,
    required double height,
    required bool dark,
    required int now,
  }) async => _answer('garden', () => bed);

  @override
  Future<void> chooseSeed({required String key, required int now}) async =>
      _answer('chooseSeed $key', () {});

  // Enfeites não entram em `calls`: vêm a qualquer hora.
  @override
  Future<String> plant({
    String? key,
    required int minutes,
    String? ghost,
    required bool dark,
    required int now,
  }) async => _art('plant');

  @override
  Future<PetFrame?> pet({required PetMood mood, required double seconds, double? touched}) async {
    if (touched != null) calls.add('pet');
    return PetFrame(svg: _art('pet'), waitMs: 60000);
  }

  @override
  Future<String> petName() async => 'Mochi';

  @override
  Future<String?> landscape({
    required double width,
    required double height,
    required bool dark,
  }) async => _art(dark ? 'landscape-dark' : 'landscape-light');

  @override
  Future<List<AgendaDay>> agenda({required int days, required int now}) async =>
      _answer('agenda $days', () => this.days);

  @override
  Future<void> addEvent({required String line, required int now}) async =>
      _answer('addEvent $line', () {});

  @override
  Future<void> deleteEvent({required String id, required int now}) async =>
      _answer('deleteEvent $id', () {});

  @override
  Future<ShelfView> shelf({required int now}) async => _answer('shelf', () => books);

  @override
  Future<void> stopAt({required String id, required int place, required int now}) async =>
      _answer('stopAt $id $place', () {});

  @override
  Future<List<NoteItem>> notes() async => _answer('notes', () => notebook);

  @override
  Future<String> saveNote({
    String? id,
    required String title,
    required String body,
    required List<String> tags,
    required int now,
  }) async => _answer('saveNote $id $title|$body|${tags.join()}', () => id ?? 'nova');

  bool noRoom = false;

  @override
  bool dailyCopyFailed() => noRoom;

  @override
  Future<void> deleteNote({required String id, required int now}) async =>
      _answer('deleteNote $id', () {});

  @override
  Future<MoneyView> money({required int now}) async => _answer('money', () => month);

  @override
  Future<void> addMoney({required String line, required int now}) async =>
      _answer('addMoney $line', () {});

  @override
  Future<void> deleteMoney({required String id, required int now}) async =>
      _answer('deleteMoney $id', () {});

  @override
  Future<List<CopyItem>> copies() async => _answer('copies', () => kept);

  @override
  Future<String> copyNow({required int now}) async => _answer('copyNow', () => '/copia.db');

  @override
  Future<void> restore({required String path, required int now}) async =>
      _answer('restore $path', () {});

  @override
  Future<String?> cloudFileName() async => _answer('cloudFileName', () => cloudName);

  @override
  Future<String?> cloudCode() async =>
      _answer('cloudCode', () => cloudName == null ? null : 'ABCD-EFGH');

  @override
  Future<void> cloudStart({required String code, required List<int> sample}) async =>
      _answer('cloudStart $code ${sample.length}', () {
        if (wrongCode) {
          throw const Failure(kind: FailureKind.invalid, message: 'a chave não abre estes dados');
        }
        cloudName = 'estudy-celular.bin';
      });

  static const keyFile = 'chave-da-conta.json';
  bool wrongCode = false;
  String? _keyRead;

  @override
  Future<CloudKeyPlan> cloudKeyStep({required List<CloudFile> files}) async {
    final key = files.where((file) => file.name == keyFile).firstOrNull;
    final device = files.where((file) => file.name.startsWith('estudy-')).firstOrNull;
    final (step, file) = switch (key) {
      final key? => key.id == _keyRead ? (CloudKeyStep.settled, null) : (CloudKeyStep.read, key),
      null when cloudName == null && device != null => (CloudKeyStep.ask, device),
      null => (CloudKeyStep.publish, null),
    };
    return _answer(
      'cloudKeyStep ${step.name}',
      () => CloudKeyPlan(
        step: step,
        file: file,
        name: keyFile,
        content: Uint8List.fromList([9]),
        others: files
            .where((file) => file.name.startsWith('estudy-') && file.name != cloudName)
            .length,
      ),
    );
  }

  @override
  Future<bool> cloudTakeKey({required CloudFile file, required List<int> content}) async =>
      _answer('cloudTakeKey ${file.id}', () {
        _keyRead = file.id;
        cloudName = 'estudy-celular.bin';
        return true;
      });

  @override
  int cloudWait({required int idleSeconds, required int failures}) =>
      failures > 0 ? 16 * failures : (idleSeconds < 180 ? 8 : 30);

  @override
  Future<void> cloudLeave() async => _answer('cloudLeave', () => cloudName = null);

  @override
  Future<void> cloudNote() async => _answer('cloudNote', () {});

  final _read = <String, String>{};

  @override
  Future<List<CloudFile>> cloudNews({required List<CloudFile> files}) async => _answer(
    'cloudNews',
    () => [
      for (final file in files)
        if (file.name.startsWith('estudy-') &&
            file.name != cloudName &&
            _read[file.id] != file.version)
          file,
    ],
  );

  @override
  Future<CloudNews> cloudReceive({required CloudFile file, required List<int> content}) async =>
      _answer('cloudReceive ${file.name} ${content.length}', () {
        _read[file.id] = file.version;
        return CloudNews(changed: newsChange, complete: true);
      });

  ProfileView me = const ProfileView(
    name: 'Estudante',
    pet: 'Mochi',
    coins: 0,
    streak: 0,
    medals: 0,
    medalsTotal: 20,
    minutes: 0,
    plants: 0,
  );

  @override
  Future<ProfileView> profile({required int now}) async => _answer('profile', () => me);

  @override
  Future<void> rename({required String name, required int now}) async =>
      _answer('rename $name', () {});

  @override
  Future<CloudPackage?> cloudOutgoing({required bool missing}) async =>
      _answer('cloudOutgoing $missing', () => outgoing);

  @override
  Future<void> cloudSent({required String digest}) async => _answer('cloudSent $digest', () {});

  LookView appearance = const LookView(theme: 'oliva', clock: 'marks', shopHidden: false);
  ShopPage store = const ShopPage(
    balance: 0,
    locked: false,
    canCheckIn: true,
    checkIns: 0,
    offers: [],
  );
  MedalsPage trophies = MedalsPage(
    medals: const [],
    prizes: const [],
    streak: 0,
    best: 0,
    shields: 0,
    days: Uint8List(35),
  );
  List<String> fresh = [];
  SoundView noises = const SoundView(
    sounds: [
      SoundItem(key: 'silence', name: 'Silêncio'),
      SoundItem(key: 'rain', name: 'Chuva'),
    ],
    chosen: 'silence',
    volume: 60,
  );

  /// O que foi para o registro.
  final journal = <String>[];

  @override
  Future<LookView> look() async => appearance;

  @override
  Future<ShopPage> shop({required int now}) async => _answer('shop', () => store);

  @override
  Future<int> checkIn({required int now}) async => _answer('checkIn', () => 5);

  @override
  Future<int> buy({required String key, required int now}) async => _answer('buy $key', () => 0);

  @override
  Future<void> equip({required String key, required int now}) async => _answer('equip $key', () {});

  @override
  Future<PetFrame> petWearing({
    required List<String> items,
    required PetMood mood,
    required double seconds,
    double? touched,
  }) async => PetFrame(svg: _art('pet'), waitMs: 60000);

  @override
  Future<String?> backdrop({
    required String item,
    required double width,
    required double height,
    required bool dark,
  }) async => _art(dark ? 'landscape-dark' : 'landscape-light');

  @override
  Future<MedalsPage> medals({required int now}) async => _answer('medals', () => trophies);

  @override
  Future<List<String>> newMedals({required int now}) async {
    final names = fresh;
    fresh = [];
    return names;
  }

  @override
  Future<void> togglePrize({required String key, required int now}) async =>
      _answer('togglePrize $key', () {});

  @override
  Future<String> prizeArt({required String key}) async => _art('pet');

  @override
  Future<SoundView> sound() async => noises;

  @override
  Future<void> chooseSound({required String key, required int volume, required int now}) async =>
      _answer(
        'chooseSound $key $volume',
        () => noises = SoundView(sounds: noises.sounds, chosen: key, volume: volume),
      );

  @override
  Future<String?> soundFile() async => '/${noises.chosen}.pcm';

  @override
  Future<bool> undoDelete({required int now}) async => _answer('undoDelete', () => true);

  @override
  Future<String> journalFile() async => _answer('journalFile', () => '/registro.txt');

  @override
  Future<void> noteScreen({required String screen}) async => journal.add('tela $screen');

  @override
  Future<void> noteFailure({required String kind, required String place}) async =>
      journal.add('falha $kind');

  @override
  void dispose() {}

  @override
  bool get isDisposed => false;
}

FocusView block(int seconds, {int planned = 25, bool paused = false, String? title}) =>
    FocusView(plannedMinutes: planned, remainingSeconds: seconds, paused: paused, title: title);

TaskItem task(String title, {int? day, bool done = false}) =>
    TaskItem(id: title, title: title, done: done, daysFromToday: day);

HabitItem habit(String title, {int color = 0, int goal = 7, List<int> done = const []}) =>
    HabitItem(
      id: title,
      title: title,
      detail: '',
      colorIndex: color,
      weeklyGoal: goal,
      days: [for (var day = 0; day < 7; day++) done.contains(day)],
      todayIndex: 2,
      doneToday: done.contains(2),
    );

/// Um dia comum, para as imagens de referência.
FakeCore sampleCore({bool dark = false}) {
  final habits = [
    habit('Ler 20 minutos', color: 4, done: [0, 1, 2]),
    habit('Correr', color: 1, goal: 3, done: [0]),
    habit('Inglês', color: 2, goal: 5, done: [0, 1]),
  ];
  return FakeCore()
    ..day = TodayView(
      events: const [
        _lecture,
        EventItem(
          id: 'monitoria',
          title: 'Monitoria de Física',
          isDeadline: false,
          allDay: false,
          startMinute: 840,
          endMinute: 900,
        ),
      ],
      overdue: [task('Relatório de laboratório', day: -1)],
      tasks: [task('Lista 3 de derivadas', day: 0), task('Separar material', day: 0, done: true)],
      habits: habits,
      focusMinutes: 75,
      coins: 425,
    )
    ..tasks = [
      task('Relatório de laboratório', day: -1),
      task('Lista 3 de derivadas', day: 0),
      task('Revisar capítulo de limites antes da prova de sexta-feira', day: 1),
      task('Prova de Cálculo', day: 12),
      task('Renovar carteirinha da biblioteca'),
    ]
    ..week = habits
    ..desk = StudiesView(
      subjects: const [
        SubjectItem(
          id: 'calculo',
          name: 'Cálculo',
          colorIndex: 1,
          doneMinutes: 140,
          targetMinutes: 240,
          examInDays: 12,
          cards: 24,
        ),
        SubjectItem(
          id: 'historia',
          name: 'História',
          colorIndex: 4,
          doneMinutes: 50,
          targetMinutes: 120,
          cards: 0,
        ),
      ],
      cards: [
        RecallItem(
          id: 'valor-medio',
          subject: 'Cálculo',
          colorIndex: 1,
          front: 'O que diz o teorema do valor médio?',
          back: 'Em algum ponto a derivada é igual à variação média.',
          nextDays: Uint32List.fromList([0, 2, 5, 9]),
        ),
      ],
      reviews: [
        RecallItem(
          id: 'integrais',
          subject: 'Cálculo',
          colorIndex: 1,
          front: 'Integrais por partes',
          back: '',
          nextDays: Uint32List.fromList([1, 2, 4, 7]),
        ),
      ],
      week: Uint32List.fromList([50, 75, 25, 0, 0, 0, 0]),
      todayIndex: 2,
    )
    ..bed = GardenPage(
      scene: _art(dark ? 'garden-dark' : 'garden-light'),
      weekPlants: 5,
      plants: 38,
      minutes: 1240,
      streak: 4,
      week: Uint32List.fromList([50, 75, 25, 0, 0, 0, 0]),
      todayIndex: 2,
      seed: 'margarida',
      almost: _tulip,
      seeds: _seeds,
    )
    ..days = const [
      AgendaDay(daysFromToday: 0, events: [_lecture]),
      AgendaDay(
        daysFromToday: 2,
        events: [
          EventItem(
            id: 'relatorio',
            title: 'Relatório de laboratório',
            isDeadline: true,
            allDay: true,
            startMinute: 0,
            endMinute: 0,
          ),
        ],
      ),
    ]
    ..books = const ShelfView(
      reading: [
        BookItem(
          id: 'dom',
          title: 'Dom Casmurro',
          author: 'Machado de Assis',
          colorIndex: 3,
          current: 112,
          total: 256,
          unit: 'pág.',
          percent: 44,
        ),
      ],
      waiting: [
        BookItem(
          id: 'vidas',
          title: 'Vidas Secas',
          author: 'Graciliano Ramos',
          colorIndex: 1,
          current: 0,
          total: 176,
          unit: 'pág.',
          percent: 0,
        ),
      ],
      finished: 7,
      goal: 12,
    )
    ..notebook = const [
      NoteItem(
        id: 'limites',
        title: 'Limites laterais',
        body: 'Quando os dois lados concordam, o limite existe.',
        tags: ['cálculo'],
        pinned: true,
      ),
      NoteItem(
        id: 'feira',
        title: 'Ideias para a feira',
        body: 'Maquete do sistema solar',
        tags: [],
        pinned: false,
      ),
    ]
    ..month = const MoneyView(
      income: 180000,
      out: 74350,
      free: 105650,
      spending: [
        SpendingItem(name: 'Mercado', spent: 41250, limit: 60000),
        SpendingItem(name: 'Transporte', spent: 13100),
      ],
      dues: [
        MoneyItem(
          id: 'internet',
          title: 'Internet',
          category: 'Casa',
          cents: 9990,
          income: false,
          daysFromToday: 5,
        ),
      ],
      recent: [
        MoneyItem(
          id: 'padaria',
          title: 'Padaria',
          category: 'Mercado',
          cents: 1850,
          income: false,
          daysFromToday: -1,
        ),
        MoneyItem(
          id: 'bolsa',
          title: 'Bolsa',
          category: 'Renda',
          cents: 180000,
          income: true,
          daysFromToday: -4,
        ),
      ],
    )
    ..me = const ProfileView(
      name: 'Estudante',
      pet: 'Mochi',
      coins: 320,
      streak: 4,
      medals: 2,
      medalsTotal: 6,
      minutes: 1240,
      plants: 38,
    )
    ..store = ShopPage(
      balance: 320,
      locked: false,
      canCheckIn: true,
      checkIns: 2,
      nextBonus: const Bonus(missing: 3, coins: 20),
      offers: _offers,
    )
    ..trophies = MedalsPage(
      medals: const [
        MedalItem(
          key: 'a',
          name: 'Primeiro broto',
          ask: 'Conclua um bloco de foco.',
          done: 1,
          needed: 1,
          daysAgo: 12,
          area: 0,
          prize: 'Lanterna',
        ),
        MedalItem(
          key: 'b',
          name: 'Cem horas',
          ask: 'Junte 100 horas de foco.',
          done: 34,
          needed: 100,
          area: 0,
        ),
        MedalItem(
          key: 'c',
          name: 'Memória viva',
          ask: 'Responda 200 cartões.',
          done: 120,
          needed: 200,
          area: 1,
        ),
        MedalItem(
          key: 'd',
          name: 'Leitor',
          ask: 'Termine 5 livros.',
          done: 5,
          needed: 5,
          daysAgo: 0,
          area: 2,
        ),
        MedalItem(
          key: 'e',
          name: 'Mesa limpa',
          ask: 'Conclua 50 tarefas.',
          done: 9,
          needed: 50,
          area: 3,
        ),
        MedalItem(
          key: 'f',
          name: 'Constância',
          ask: 'Marque um hábito por 30 dias.',
          done: 0,
          needed: 30,
          area: 4,
        ),
      ],
      prizes: const [
        PrizeItem(
          key: 'lanterna',
          name: 'Lanterna',
          onPet: false,
          owned: true,
          used: false,
          medal: 'Primeiro broto',
        ),
        PrizeItem(
          key: 'capelo',
          name: 'Capelo',
          onPet: true,
          owned: false,
          used: false,
          medal: 'Memória viva',
        ),
      ],
      streak: 4,
      best: 11,
      shields: 1,
      days: Uint8List.fromList([
        for (var day = 0; day < 35; day++) day == 30 ? 2 : (day % 6 == 0 ? 0 : 1),
      ]),
    )
    ..kept = const [
      CopyItem(path: '/copia-de-hoje.db', takenAt: 1798621800, automatic: true, bytes: 812000),
      CopyItem(path: '/copia-minha.db', takenAt: 1798556400, automatic: false, bytes: 2400000),
    ];
}

ShopOffer _offer(
  String key,
  String name,
  Aisle aisle,
  Offering offering, {
  int price = 0,
  int rarity = 0,
  String note = '',
  Preview preview = const Preview(pet: []),
  List<String> elsewhere = const [],
}) => ShopOffer(
  key: key,
  name: name,
  note: note,
  aisle: aisle,
  rarity: rarity,
  offering: offering,
  price: price,
  preview: preview,
  elsewhere: elsewhere,
);

final _offers = [
  _offer(
    'conjunto_boreal',
    'Noite boreal',
    Aisle.sets,
    Offering.forSale,
    price: 2380,
    rarity: 2,
    note: 'Aurora sobre o lago, eclipse e o Cometa.',
    preview: const Preview(
      theme: 'lavanda',
      clock: 'eclipse',
      backdrop: 'fundo_aurora',
      pet: ['cometa'],
    ),
    elsewhere: const ['Ébano'],
  ),
  for (final (key, name, offering, price) in [
    ('lavanda', 'Lavanda', Offering.forSale, 200),
    ('oliva', 'Jardim de oliva', Offering.worn, 0),
    ('sakura', 'Cerejeira', Offering.owned, 0),
  ])
    _offer(
      'tema_$key',
      name,
      Aisle.themes,
      offering,
      price: price,
      preview: Preview(theme: key, backdrop: 'tema_$key', pet: const []),
    ),
  _offer(
    'raposa',
    'Raposa',
    Aisle.pets,
    Offering.forSale,
    price: 300,
    preview: const Preview(pet: ['raposa']),
  ),
  for (final (key, name) in [('koi', 'Carpas'), ('moons', 'Fases da lua'), ('marks', 'Marcas')])
    _offer(
      'relogio_$key',
      name,
      Aisle.clocks,
      Offering.forSale,
      price: 120,
      preview: Preview(clock: key, pet: const []),
    ),
  _offer(
    'fundo_mar',
    'Mar calmo',
    Aisle.backdrops,
    Offering.forSale,
    price: 80,
    preview: const Preview(backdrop: 'fundo_mar', pet: []),
  ),
  _offer(
    'acessorio_laco',
    'Laço',
    Aisle.accessories,
    Offering.worn,
    preview: const Preview(pet: ['acessorio_laco']),
  ),
];

const _lecture = EventItem(
  id: 'aula',
  title: 'Aula de Cálculo',
  isDeadline: false,
  allDay: false,
  startMinute: 750,
  endMinute: 850,
);

SeedItem _seed(
  String key,
  String name,
  String kind, {
  int rarity = 0,
  int done = 1,
  int needed = 1,
  int grown = 0,
  String rule = 'primeira semente',
}) => SeedItem(
  key: key,
  name: name,
  rule: rule,
  done: done,
  needed: needed,
  earned: done >= needed,
  rarity: rarity,
  kind: kind,
  grown: grown,
);

final _tulip = _seed('tulipa', 'Tulipa', 'Flor', done: 8, needed: 10, rule: '10 blocos concluídos');

final _seeds = [
  _seed('margarida', 'Margarida', 'Flor', grown: 21),
  _seed('girassol', 'Girassol', 'Flor', grown: 9),
  _seed('pinheiro', 'Pinheiro', 'Árvore', grown: 8),
  _tulip,
  _seed('ipe', 'Ipê-amarelo', 'Árvore', rarity: 1, grown: 2),
  _seed(
    'vitoria',
    'Vitória-régia',
    'Flor',
    rarity: 1,
    done: 3,
    needed: 7,
    rule: '7 dias seguidos de foco',
  ),
  _seed(
    'boreal',
    'Árvore boreal',
    'Árvore',
    rarity: 2,
    done: 20,
    needed: 100,
    rule: '100 horas de foco',
  ),
];

/// Android de mentira.
class FakeDevice implements Device {
  final calls = <String>[];
  final flags = <String, bool>{};
  bool onPlan = false;
  int get tokens => calls.where((call) => call.startsWith('driveToken')).length;
  String? picked;
  Exception? refusal;

  @override
  Future<String> filesDir() async => '/';

  @override
  Future<bool> countDown({
    required DateTime end,
    required String title,
    required String doneTitle,
    required String doneText,
  }) async {
    calls.add('countDown $title ${end.hour}:${end.minute}');
    return allowed;
  }

  bool allowed = true;
  final numbers = <String, int>{};

  @override
  Future<int> number(String name) async => numbers[name] ?? 0;

  @override
  Future<void> setNumber(String name, int value) async => numbers[name] = value;

  @override
  Future<void> stopCountDown() async => calls.add('stopCountDown');

  @override
  Future<void> playSound({required String path, required int volume}) async =>
      calls.add('playSound $path $volume');

  @override
  Future<void> stopSound() async => calls.add('stopSound');

  @override
  Future<bool> saveOutside({required String path, required String name}) async {
    calls.add('saveOutside $path $name');
    return true;
  }

  @override
  Future<String?> pickFile() async => picked;

  @override
  Future<String> driveToken({required bool ask}) async {
    calls.add('driveToken $ask');
    if (refusal case final refusal?) throw refusal;
    return 'token';
  }

  @override
  Future<bool> metered() async => onPlan;

  @override
  Future<bool> flag(String name) async => flags[name] ?? false;

  @override
  Future<void> setFlag(String name, {required bool value}) async => flags[name] = value;
}
