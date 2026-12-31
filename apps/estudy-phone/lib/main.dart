import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated.dart' show ExternalLibrary;

import 'src/app.dart';
import 'src/bridge/api.dart';
import 'src/bridge/frb_generated.dart';

/// Pasta privada do app, vinda do `MainActivity`; dispensa o pacote `path_provider`.
const _files = MethodChannel('estudy/files');

void main() {
  WidgetsFlutterBinding.ensureInitialized();
  runApp(const StudyApp(open: _openCore));
}

Future<Core> _openCore(int now) async {
  if (!RustLib.instance.initialized) {
    await RustLib.init(externalLibrary: ExternalLibrary.open('libestudy_bridge.so'));
  }
  final root = await _files.invokeMethod<String>('dir');
  return Core.open(root: root!, now: now);
}
