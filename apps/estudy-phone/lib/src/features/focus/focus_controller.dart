import 'dart:async';

import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';

import '../../bridge/api.dart';
import '../../shared/study.dart';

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
  FocusResult? lastResult;
  Object? error;

  /// `false` até a primeira leitura terminar.
  bool ready = false;

  Timer? _ticker;
  late DateTime _readAt;
  bool _busy = false;
  bool _disposed = false;

  bool get busy => _busy;

  /// Lê o bloco do núcleo e grava o que terminou com o app fechado.
  Future<void> sync() => _run((core) async {});

  Future<void> start(int minutes, String? taskId) => _run((core) async {
    await core.startFocus(minutes: minutes, taskId: taskId, now: study.now);
    lastResult = null;
  });

  Future<void> pause() => _run((core) => core.pauseFocus(now: study.now));

  Future<void> resume() => _run((core) => core.resumeFocus(now: study.now));

  Future<void> finish() => _run(_finish);

  Future<void> _finish(Core core) async {
    lastResult = await core.finishFocus(now: study.now);
    study.refresh();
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
    _setTicker();
    notifyListeners();
  }

  Future<void> _read() async {
    final view = await study.core.focus(now: study.now);
    if (_disposed) return;
    _readAt = study.clock();
    block = view;
    remaining.value = view?.remainingSeconds ?? 0;
  }

  void _setTicker() {
    final block = this.block;
    _ticker?.cancel();
    _ticker = block == null || block.paused || error != null
        ? null
        : Timer.periodic(const Duration(seconds: 1), (_) => _tick(block));
  }

  void _tick(FocusView block) {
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
