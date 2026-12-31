part of '../clock_face.dart';

const _tau = 2 * math.pi;

/// As cores do tema que os desenhos usam.
typedef _Palette = ({Color card, Color muted, Color text, Color vivid, bool dark});

Color _faded(Color color, double alpha) => color.withValues(alpha: alpha);

/// Mistura opaca de `base` com `over`.
Color _mix(Color base, Color over, double amount) =>
    Color.lerp(base, over, amount)!.withValues(alpha: 1);

/// Valor entre 0 e 1 que parece aleatório e não muda entre quadros.
double _scatter(int index) {
  final wave = math.sin(index * 12.9898 + 4.1) * 4375.85;
  return wave - wave.floorToDouble();
}

/// Ângulo de uma fração da volta, a partir do topo.
double _angle(double turn) => turn * _tau - math.pi / 2;

Offset _polar(Offset center, double radians, double reach) =>
    center + Offset(math.cos(radians), math.sin(radians)) * reach;

extension on Path {
  void start(Offset to) => moveTo(to.dx, to.dy);
  void line(Offset to) => lineTo(to.dx, to.dy);
  void quad(Offset bend, Offset to) => quadraticBezierTo(bend.dx, bend.dy, to.dx, to.dy);
  void cubic(Offset a, Offset b, Offset to) => cubicTo(a.dx, a.dy, b.dx, b.dy, to.dx, to.dy);
}

Path _polygon(Iterable<Offset> points) => Path()..addPolygon(points.toList(), true);

/// Um mostrador num instante. Os raios internos são frações de [half].
class _Dial {
  _Dial({required this.canvas, required this.center, required this.half, required this.look});

  final Canvas canvas;
  final Offset center;

  /// Metade do lado do quadrado em que ele cabe.
  final double half;
  final _ClockPainter look;

  double get progress => look.progress;
  Color get color => look.color;
  double get time => look.time.value;
  _Palette get theme => look.palette;
  Color get sunColor => theme.dark ? ClockInks.duskSun : ClockInks.daySun;
  Color get track => _mix(theme.card, theme.muted, 0.2);

  ({Color leaf, Color wood}) get land {
    final (day, dusk) = ClockInks.land[look.theme] ?? ClockInks.land['oliva']!;
    return theme.dark ? dusk : day;
  }

  void draw() => switch (look.face) {
    ClockFace.marks => marks(),
    ClockFace.ring => ring(),
    ClockFace.orbit => orbit(),
    ClockFace.kitchen => kitchen(),
    ClockFace.flower => flower(),
    ClockFace.leaves => leaves(),
    ClockFace.snowflake => snowflake(),
    ClockFace.candles => candles(),
    ClockFace.vinyl => vinyl(),
    ClockFace.moons => moons(),
    ClockFace.train => train(),
    ClockFace.koi => koi(),
    ClockFace.hourglass => hourglass(),
    ClockFace.eclipse => eclipse(),
    ClockFace.bubbles => bubbles(),
    ClockFace.compass => compass(),
    ClockFace.coin => coin(),
  };

  Offset at(double turn, double radius) => _polar(center, _angle(turn), radius * half);

  /// Ponto a [along] no sentido dos ponteiros e [out] para fora de um lugar do anel.
  Offset spot((double, double) place, double along, double out) {
    final (turn, radius) = place;
    final sin = math.sin(_angle(turn));
    final cos = math.cos(_angle(turn));
    final reach = (radius + out) * half;
    final slide = along * half;
    return center + Offset(reach * cos - slide * sin, reach * sin + slide * cos);
  }

  /// Quanto da peça [index] de [count] já acendeu.
  double share(int index, int count) => (progress * count - index).clamp(0.0, 1.0);

  Paint _pen(Color ink, double width) => Paint()
    ..color = ink
    ..style = PaintingStyle.stroke
    ..strokeWidth = math.max(width * half, 1)
    ..strokeCap = StrokeCap.round;

  void fill(Path path, Color ink) => canvas.drawPath(path, Paint()..color = ink);

  void stroke(Path path, Color ink, double width) => canvas.drawPath(path, _pen(ink, width));

  /// Círculo cheio com o raio em pontos.
  void dot(Offset at, double radius, Color ink) =>
      canvas.drawCircle(at, radius, Paint()..color = ink);

  void disc(double radius, Color ink) => dot(center, radius * half, ink);

  void hoop(double radius, Color ink, double width) =>
      canvas.drawCircle(center, radius * half, _pen(ink, width));

  void segment(Offset from, Offset to, Color ink, double width) =>
      canvas.drawLine(from, to, _pen(ink, width));

  void arc(double radius, (double, double) turns, Color ink, double width) {
    final (from, to) = turns;
    final bounds = Rect.fromCircle(center: center, radius: radius * half);
    canvas.drawArc(bounds, _angle(from), (to - from) * _tau, false, _pen(ink, width));
  }

  /// Trilha e arco do andamento no raio dado.
  void band(double radius, double width) {
    hoop(radius, track, width);
    if (progress <= 0.001) return;
    arc(radius, (0, progress), color, width);
  }
}
