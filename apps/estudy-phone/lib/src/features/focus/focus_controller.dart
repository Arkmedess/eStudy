import 'dart:async';

import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';

import '../../bridge/api.dart';
import '../../shared/focus_target.dart';
import '../../shared/study.dart';

/// Duração do bloco e da pausa que vem depois, em minutos.
enum FocusPlan {
  classic(25, 5),
  long(50, 10),
  short(15, 3);

  const FocusPlan(this.minutes, this.rest);

  final int minutes;
  final int rest;
}

/// Acompanha o bloco de foco guardado no núcleo.
///
/// Só há temporizador com um bloco correndo e o app na frente; o tempo vem sempre do relógio.
class FocusController extends ChangeNotifier with WidgetsBindingObserver {
  FocusController(this.study) {
    WidgetsBinding.instance.addObserver(this);
    unawaited(sync());
  }

  final Study study;

  /// Segundos que faltam, separado para redesenhar só o relógio.
  final remaining = ValueNotifier<int>(0);

  FocusView? block;

  /// Escolhas do próximo bloco; ficam ao trocar de aba.
  FocusPlan plan = FocusPlan.classic;
  FocusTarget? target;

  /// Fim da pausa entre blocos, que não vai para o banco.
  DateTime? _restEnds;
  FocusResult? lastResult;
  Object? error;

  /// `false` até a primeira leitura terminar.
  bool ready = false;

  Timer? _ticker;
  late DateTime _readAt;
  bool _busy = false;
  bool _disposed = false;

  bool get busy => _busy;

  bool get resting => _restEnds != null;

  void choose({FocusPlan? plan}) {
    this.plan = plan ?? this.plan;
    lastResult = null;
    notifyListeners();
  }

  void aim(FocusTarget? target) {
    this.target = target;
    notifyListeners();
  }

  /// Lê o bloco do núcleo e grava o que terminou com o app fechado.
  Future<void> sync() => _run((core) async {});

  Future<void> start() => _run((core) async {
    _restEnds = null;
    await core.startFocus(
      minutes: plan.minutes,
      taskId: target?.taskId,
      subjectId: target?.subjectId,
      now: study.now,
    );
    lastResult = null;
    target = null;
  });

  Future<void> pause() => _run((core) => core.pauseFocus(now: study.now));

  Future<void> resume() => _run((core) => core.resumeFocus(now: study.now));

  Future<void> finish() => _run(_finish);

  /// Conta a pausa entre dois blocos.
  void rest() {
    _restEnds = study.clock().add(Duration(minutes: plan.rest));
    lastResult = null;
    remaining.value = plan.rest * 60;
    _follow();
    notifyListeners();
  }

  void endRest() {
    _restEnds = null;
    _follow();
    notifyListeners();
  }

  Future<void> _finish(Core core) async {
    lastResult = await core.finishFocus(now: study.now);
    study.saved();
  }

  /// Um pedido por vez: dois toques seguidos não gravam duas coisas.
  Future<void> _run(Future<void> Function(Core core) action) async {
    if (_busy) return;
    _busy = true;
    if (ready) notifyListeners();
    try {
      await action(study.core);
      await _read();
      if (block?.remainingSeconds == 0) {
        await _finish(study.core);
        await _read();
        await HapticFeedback.vibrate();
      }
      error = null;
    } on Object catch (caught) {
      error = caught;
    }
    _busy = false;
    ready = true;
    if (_disposed) return;
    _follow();
    notifyListeners();
  }

  Future<void> _read() async {
    final view = await study.core.focus(now: study.now);
    if (_disposed) return;
    _readAt = study.clock();
    block = view;
    if (view != null) _restEnds = null;
    if (!resting) remaining.value = view?.remainingSeconds ?? 0;
  }

  /// Liga o relógio da tela e a contagem do Android, ou desliga os dois.
  void _follow() {
    final block = this.block;
    final running = block != null && !block.paused && error == null;
    _ticker?.cancel();
    _ticker = running || resting
        ? Timer.periodic(const Duration(seconds: 1), (_) => _tick())
        : null;
    unawaited(_countDown(running ? block : null));
  }

  /// O aviso é um extra: sem permissão ou em um aparelho que o recuse, o bloco segue igual.
  Future<void> _countDown(FocusView? block) async {
    try {
      if (block != null) {
        await study.device.countDown(
          end: _readAt.add(Duration(seconds: block.remainingSeconds)),
          title: block.title ?? 'Em foco',
          doneTitle: 'Bloco terminado',
          doneText: 'Hora da pausa.',
        );
      } else if (_restEnds case final end?) {
        await study.device.countDown(
          end: end,
          title: 'Pausa',
          doneTitle: 'A pausa acabou',
          doneText: 'Pronto para outro bloco?',
        );
      } else {
        await study.device.stopCountDown();
      }
    } on Exception {
      return;
    }
  }

  void _tick() {
    if (_restEnds case final end?) {
      final left = end.difference(study.clock()).inSeconds;
      remaining.value = left.clamp(0, plan.rest * 60);
      if (left <= 0) {
        HapticFeedback.vibrate().ignore();
        endRest();
      }
      return;
    }
    final block = this.block;
    if (block == null) return;
    final left = block.remainingSeconds - study.clock().difference(_readAt).inSeconds;
    remaining.value = left.clamp(0, block.plannedMinutes * 60);
    if (left <= 0) unawaited(sync());
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (state == AppLifecycleState.resumed) {
      unawaited(sync());
    } else if (state == AppLifecycleState.paused) {
      _ticker?.cancel();
    }
  }

  @override
  void dispose() {
    _disposed = true;
    WidgetsBinding.instance.removeObserver(this);
    _ticker?.cancel();
    remaining.dispose();
    super.dispose();
  }
}
