import 'dart:async';

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';
import 'package:vector_graphics/vector_graphics.dart';

import '../bridge/api.dart';
import '../bridge/api/garden.dart';
import 'art.dart';
import 'study.dart';

/// O pet do computador, vivo: respira, pisca e gosta de carinho.
///
/// Entre um quadro e outro não há trabalho nenhum; escondido ou sem animações, ele para.
class PetView extends StatefulWidget {
  const PetView({
    required this.study,
    required this.size,
    this.mood = PetMood.sit,
    this.wearing = const [],
    super.key,
  });

  final Study study;
  final PetMood mood;
  final double size;

  /// Itens da Loja que ele experimenta; vazio mostra o pet como está.
  final List<String> wearing;

  @override
  State<PetView> createState() => _PetViewState();
}

class _PetViewState extends State<PetView> with WidgetsBindingObserver {
  /// Piscadas repetem os mesmos quadros.
  final _drawn = <String, PictureInfo>{};
  final _alive = Stopwatch()..start();
  Stopwatch? _petted;
  PictureInfo? _frame;
  Timer? _wait;
  int _turn = 0;
  bool _visible = true;
  bool _still = false;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    _visible = TickerMode.valuesOf(context).enabled;
    _still = MediaQuery.disableAnimationsOf(context);
    unawaited(_next());
  }

  @override
  void didUpdateWidget(PetView old) {
    super.didUpdateWidget(old);
    if (old.mood != widget.mood) {
      _alive.reset();
      unawaited(_next());
    }
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (state == AppLifecycleState.resumed) {
      unawaited(_next());
    } else if (state == AppLifecycleState.paused) {
      _turn++;
      _wait?.cancel();
    }
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    _wait?.cancel();
    for (final info in _drawn.values) {
      info.picture.dispose();
    }
    super.dispose();
  }

  Future<void> _next() async {
    _wait?.cancel();
    final turn = ++_turn;
    if (!_visible && _frame != null) return;
    try {
      final frame = await _ask(widget.study.core);
      final info = frame == null ? null : _drawn[frame.svg] ?? await drawing(frame.svg);
      if (!mounted || turn != _turn) {
        if (info != null && !_drawn.containsValue(info)) info.picture.dispose();
        return;
      }
      setState(() => _frame = info);
      if (frame == null || info == null) return;
      _keep(frame.svg, info);
      if (_petted case final since? when _seconds(since) > 4) _petted = null;
      if (_still || !_visible) return;
      _wait = Timer(Duration(milliseconds: frame.waitMs.clamp(_shortest, 60000)), _next);
    } on Object {
      // Enfeite: se falhar, a tela continua sem ele; quem lê dados já mostra o erro.
      if (mounted) setState(() => _frame = null);
    }
  }

  Future<PetFrame?> _ask(Core core) {
    final mood = widget.mood;
    final seconds = _still ? 0.0 : _seconds(_alive);
    final touched = _petted == null ? null : _seconds(_petted!);
    return widget.wearing.isEmpty
        ? core.pet(mood: mood, seconds: seconds, touched: touched)
        : core.petWearing(items: widget.wearing, mood: mood, seconds: seconds, touched: touched);
  }

  void _keep(String svg, PictureInfo info) {
    _drawn
      ..remove(svg)
      ..[svg] = info;
    if (_drawn.length > 24) _drawn.remove(_drawn.keys.first)!.picture.dispose();
  }

  /// Comemorando, o desenho muda a cada 180 ms; pedir antes só gastaria bateria.
  int get _shortest => widget.mood == PetMood.cheer && _petted == null ? 180 : 33;

  static double _seconds(Stopwatch watch) => watch.elapsedMilliseconds / 1000;

  void _pet() {
    HapticFeedback.selectionClick().ignore();
    _petted = Stopwatch()..start();
    unawaited(_next());
  }

  @override
  Widget build(BuildContext context) {
    final frame = _frame;
    if (frame == null) return SizedBox.square(dimension: widget.size);
    return Semantics(
      container: true,
      button: true,
      label: 'Fazer carinho no pet',
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onTap: _pet,
        child: RepaintBoundary(
          child: CustomPaint(size: Size.square(widget.size), painter: _PetPainter(frame)),
        ),
      ),
    );
  }
}

class _PetPainter extends CustomPainter {
  const _PetPainter(this.frame);

  final PictureInfo frame;

  @override
  void paint(Canvas canvas, Size size) => paintDrawing(canvas, frame, size);

  @override
  bool shouldRepaint(_PetPainter old) => old.frame != frame;
}
