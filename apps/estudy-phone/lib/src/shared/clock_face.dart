/// Mostradores do relógio de foco, portados de `estudy-ui-kit/src/clock_face.rs`.
library;

import 'dart:math' as math;

import 'package:flutter/scheduler.dart';
import 'package:material_ui/material_ui.dart';

import '../theme/clock_inks.dart';
import '../theme/tokens.dart';

part 'clock_face/common.dart';
part 'clock_face/dial.dart';
part 'clock_face/legendary.dart';
part 'clock_face/motif.dart';
part 'clock_face/rare.dart';

/// Um mostrador; o nome é a chave gravada.
enum ClockFace {
  marks,
  ring,
  orbit,
  kitchen,
  flower,
  leaves,
  snowflake,
  candles,
  vinyl,
  moons,
  train,
  koi,
  hourglass,
  eclipse,
  bubbles,
  compass,
  coin;

  static ClockFace? fromKey(String key) => values.asNameMap()[key];

  /// Se o mostrador se mexe: os raros e o lendário.
  bool get moves => index >= train.index;

  /// Raio livre para o tempo, como parte da metade do lado: até onde nenhum traço chega.
  double get core => switch (this) {
    marks => 0.6,
    ring => 0.77,
    orbit => 0.71,
    kitchen => 0.65,
    flower => 0.61,
    leaves => 0.65,
    snowflake => 0.58,
    candles => 0.64,
    vinyl => 0.61,
    moons => 0.65,
    train => 0.66,
    koi => 0.64,
    hourglass => 0.58,
    // O brilho do anel de diamante entra no miolo pelo alto, à direita.
    eclipse => 0.58,
    bubbles => 0.64,
    compass => 0.6,
    coin => 0.62,
  };

  /// Se o miolo é escuro também no modo claro, e pede o texto do tema escuro.
  bool get hasNightCore => this == eclipse;
}

/// Desenha trilha e andamento no espaço que receber; o miolo fica livre para o tempo.
class ClockFaceView extends StatefulWidget {
  const ClockFaceView({
    super.key,
    required this.face,
    required this.progress,
    required this.color,
    this.theme = 'oliva',
    this.still = false,
  });

  final ClockFace face;

  /// De 0 a 1.
  final double progress;
  final Color color;

  /// Nome curto do tema: escolhe o enfeite e a paisagem.
  final String theme;

  /// Parado mesmo que o mostrador se mexa, como nas miniaturas.
  final bool still;

  @override
  State<ClockFaceView> createState() => _ClockFaceViewState();
}

class _ClockFaceViewState extends State<ClockFaceView> with SingleTickerProviderStateMixin {
  /// Quadros por segundo do movimento.
  static const _rate = 20;

  /// Quanto ele se mexe ao aparecer ou ao toque; parado, não gasta bateria.
  static const _breeze = Duration(seconds: 5);

  /// Segundos de brisa já desenhados.
  final _time = ValueNotifier<double>(0);
  late final Ticker _ticker = createTicker(_tick);
  double _start = 0;

  void _tick(Duration elapsed) {
    final step = elapsed.inMicroseconds * _rate ~/ Duration.microsecondsPerSecond;
    _time.value = _start + step / _rate;
    if (elapsed >= _breeze) _ticker.stop();
  }

  void _blow() {
    _ticker.stop();
    if (!widget.face.moves || widget.still || MediaQuery.disableAnimationsOf(context)) return;
    _start = _time.value;
    // O futuro só termina quando o ticker para; não há o que esperar.
    _ticker.start().ignore();
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    _blow();
  }

  @override
  void didUpdateWidget(ClockFaceView oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.face != widget.face || oldWidget.still != widget.still) _blow();
  }

  @override
  void dispose() {
    _ticker.dispose();
    _time.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final colors = StudyColors.of(context);
    final painter = _ClockPainter(
      face: widget.face,
      progress: widget.progress.clamp(0.0, 1.0),
      color: widget.color,
      theme: widget.theme,
      palette: (
        card: colors.card,
        muted: colors.muted,
        text: colors.text,
        vivid: colors.vivid,
        dark: Theme.of(context).brightness == Brightness.dark,
      ),
      time: _time,
    );
    final drawn = RepaintBoundary(
      child: CustomPaint(size: Size.infinite, painter: painter),
    );
    if (!widget.face.moves || widget.still) return drawn;
    return GestureDetector(
      behavior: HitTestBehavior.opaque,
      excludeFromSemantics: true,
      onTap: _blow,
      child: drawn,
    );
  }
}

class _ClockPainter extends CustomPainter {
  _ClockPainter({
    required this.face,
    required this.progress,
    required this.color,
    required this.theme,
    required this.palette,
    required this.time,
  }) : super(repaint: time);

  final ClockFace face;
  final double progress;
  final Color color;
  final String theme;
  final _Palette palette;
  final ValueNotifier<double> time;

  @override
  void paint(Canvas canvas, Size size) => _Dial(
    canvas: canvas,
    center: size.center(Offset.zero),
    half: size.shortestSide * 0.5,
    look: this,
  ).draw();

  @override
  bool shouldRepaint(_ClockPainter old) =>
      old.face != face ||
      old.progress != progress ||
      old.color != color ||
      old.theme != theme ||
      old.palette != palette;
}
