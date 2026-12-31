import 'dart:ui';

import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated.dart' show ExternalLibrary;

import 'src/app.dart';
import 'src/bridge/api.dart';
import 'src/bridge/frb_generated.dart';
import 'src/shared/device.dart';
import 'src/shared/journal.dart';

void main() {
  WidgetsFlutterBinding.ensureInitialized();
  FlutterError.onError = (details) {
    FlutterError.presentError(details);
    Journal.failure(details.exception, details.stack);
  };
  PlatformDispatcher.instance.onError = (error, stack) {
    Journal.failure(error, stack);
    return true;
  };
  // O Android 15 já desenha até a borda; nos anteriores é preciso pedir.
  SystemChrome.setEnabledSystemUIMode(SystemUiMode.edgeToEdge).ignore();
  runApp(const StudyApp(open: _openCore));
}

Future<Core> _openCore(int now) async {
  if (!RustLib.instance.initialized) {
    await RustLib.init(externalLibrary: ExternalLibrary.open('libestudy_bridge.so'));
  }
  return Core.open(root: await const Device().filesDir(), now: now);
}
