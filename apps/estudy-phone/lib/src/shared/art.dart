import 'dart:async';
import 'dart:ui' as ui;

import 'package:flutter/foundation.dart';
import 'package:material_ui/material_ui.dart';
import 'package:vector_graphics/vector_graphics.dart';
import 'package:vector_graphics_compiler/vector_graphics_compiler.dart' show encodeSvg;

import '../bridge/api.dart';
import 'journal.dart';
import 'study.dart';

/// Acima deste tamanho a conversão sai da linha principal: a cena do jardim travaria a rolagem.
const _heavy = 60 * 1024;

/// Converte um desenho do núcleo (`estudy-art`) em imagem vetorial.
Future<PictureInfo> drawing(String svg) async {
  final bytes = svg.length > _heavy ? await compute(_encode, svg) : _encode(svg);
  return vg.loadPicture(_Bytes(bytes), null);
}

Uint8List _encode(String svg) => encodeSvg(
  xml: svg,
  debugName: '',
  enableClippingOptimizer: false,
  enableMaskingOptimizer: false,
  enableOverdrawOptimizer: false,
);

class _Bytes extends BytesLoader {
  const _Bytes(this.bytes);

  final Uint8List bytes;

  @override
  Future<ByteData> loadBytes(BuildContext? context) =>
      SynchronousFuture(ByteData.sublistView(bytes));
}

/// Desenho parado. Vira uma imagem do tamanho da tela uma vez só, e a rolagem não refaz os traços.
class Art extends StatefulWidget {
  const Art(this.svg, {required this.size, this.fit = BoxFit.contain, super.key});

  final String svg;
  final Size size;
  final BoxFit fit;

  @override
  State<Art> createState() => _ArtState();
}

class _ArtState extends State<Art> {
  ui.Image? _image;
  (String, Size, double)? _shown;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    _draw().ignore();
  }

  @override
  void didUpdateWidget(Art old) {
    super.didUpdateWidget(old);
    _draw().ignore();
  }

  @override
  void dispose() {
    _image?.dispose();
    super.dispose();
  }

  Future<void> _draw() async {
    final wanted = (widget.svg, widget.size, MediaQuery.devicePixelRatioOf(context));
    if (wanted == _shown) return;
    _shown = wanted;
    final info = await drawing(widget.svg);
    final image = mounted && wanted == _shown ? _raster(info, widget, wanted.$3) : null;
    info.picture.dispose();
    if (image == null) return;
    final old = _image;
    setState(() => _image = image);
    old?.dispose();
  }

  static ui.Image _raster(PictureInfo info, Art art, double ratio) {
    final size = art.size;
    final recorder = ui.PictureRecorder();
    paintDrawing(Canvas(recorder)..scale(ratio), info, size, art.fit);
    final picture = recorder.endRecording();
    final image = picture.toImageSync((size.width * ratio).ceil(), (size.height * ratio).ceil());
    picture.dispose();
    return image;
  }

  @override
  Widget build(BuildContext context) => SizedBox.fromSize(
    size: widget.size,
    child: _image == null ? null : RawImage(image: _image, fit: BoxFit.fill),
  );
}

/// Desenho pedido ao núcleo; o lugar fica vazio até ele chegar.
class ArtFrom extends StatefulWidget {
  const ArtFrom({
    required this.study,
    required this.name,
    required this.size,
    required this.load,
    this.fit = BoxFit.contain,
    super.key,
  });

  final Study study;

  /// Muda quando o desenho pedido é outro.
  final String name;
  final Size size;
  final Future<String?> Function(Core core) load;
  final BoxFit fit;

  @override
  State<ArtFrom> createState() => _ArtFromState();
}

class _ArtFromState extends State<ArtFrom> {
  String? _svg;

  @override
  void initState() {
    super.initState();
    unawaited(_read());
  }

  @override
  void didUpdateWidget(ArtFrom old) {
    super.didUpdateWidget(old);
    if (old.name != widget.name || old.size != widget.size) unawaited(_read());
  }

  Future<void> _read() async {
    final name = widget.name;
    try {
      final svg = await widget.load(widget.study.core);
      if (mounted && name == widget.name) setState(() => _svg = svg);
    } on Object catch (error, stack) {
      // Enfeite: o nome ao lado já basta.
      Journal.failure(error, stack);
    }
  }

  @override
  Widget build(BuildContext context) => switch (_svg) {
    null => SizedBox.fromSize(size: widget.size),
    final svg => Art(svg, size: widget.size, fit: widget.fit),
  };
}

/// Pinta o desenho inteiro em `size`, encostado embaixo: plantas e pets têm chão.
void paintDrawing(Canvas canvas, PictureInfo info, Size size, [BoxFit fit = BoxFit.contain]) {
  final fitted = applyBoxFit(fit, info.size, size);
  final scale = fitted.destination.width / fitted.source.width;
  final box = Alignment.bottomCenter.inscribe(info.size * scale, Offset.zero & size);
  canvas
    ..save()
    ..translate(box.left, box.top)
    ..scale(scale)
    ..drawPicture(info.picture)
    ..restore();
}
