import 'package:estudy_phone/src/bridge/api.dart';

/// Núcleo de mentira: guarda em memória e registra o que as telas pediram.
class FakeCore implements Core {
  TodayView day = const TodayView(events: [], overdue: [], tasks: [], habits: [], focusMinutes: 0);
  List<TaskItem> tasks = [];
  List<HabitItem> week = [];
  FocusView? running;
  FocusResult? result = const FocusResult(minutes: 25, coins: 5);
  Failure? failure;
  final calls = <String>[];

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
  Future<void> addTask({required String title, int? inDays, required int now}) async =>
      _answer('addTask $title $inDays', () {
        tasks = [
          ...tasks,
          TaskItem(id: '${tasks.length}', title: title, done: false, daysFromToday: inDays),
        ];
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
  Future<FocusView> startFocus({required int minutes, String? taskId, required int now}) async =>
      _answer('startFocus $minutes $taskId', () => running = block(minutes * 60, planned: minutes));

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
FakeCore sampleCore() {
  final habits = [
    habit('Ler 20 minutos', color: 4, done: [0, 1, 2]),
    habit('Correr', color: 1, goal: 3, done: [0]),
    habit('Inglês', color: 2, goal: 5, done: [0, 1]),
  ];
  return FakeCore()
    ..day = TodayView(
      events: const [
        EventItem(title: 'Aula de Cálculo', allDay: false, startMinute: 480, endMinute: 580),
        EventItem(title: 'Monitoria de Física', allDay: false, startMinute: 840, endMinute: 900),
      ],
      overdue: [task('Relatório de laboratório', day: -1)],
      tasks: [task('Lista 3 de derivadas', day: 0), task('Separar material', day: 0, done: true)],
      habits: habits,
      focusMinutes: 75,
    )
    ..tasks = [
      task('Relatório de laboratório', day: -1),
      task('Lista 3 de derivadas', day: 0),
      task('Revisar capítulo de limites antes da prova de sexta-feira', day: 1),
      task('Prova de Cálculo', day: 12),
      task('Renovar carteirinha da biblioteca'),
    ]
    ..week = habits;
}
