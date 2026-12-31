import 'package:flutter/foundation.dart';

import '../bridge/api.dart';

/// Relógio do app, trocado nos testes.
typedef Clock = DateTime Function();

/// Hora do relógio da pessoa em segundos, sem fuso, como o núcleo espera.
int wallSeconds(DateTime time) =>
    DateTime.utc(
      time.year,
      time.month,
      time.day,
      time.hour,
      time.minute,
      time.second,
    ).millisecondsSinceEpoch ~/
    1000;

/// O núcleo aberto; avisa as telas quando algo foi gravado.
class Study extends ChangeNotifier {
  Study(this.core, {this.clock = DateTime.now});

  final Core core;
  final Clock clock;

  int get now => wallSeconds(clock());

  /// Grava e manda as telas lerem de novo.
  Future<void> change(Future<void> Function(Core core, int now) action) async {
    await action(core, now);
    refresh();
  }

  /// Relê tudo, por exemplo quando o app volta ao primeiro plano em outro dia.
  void refresh() => notifyListeners();
}

/// Texto de um erro para a pessoa.
String explain(Object error) {
  if (error is Failure) {
    return switch (error.kind) {
      FailureKind.invalid => error.message[0].toUpperCase() + error.message.substring(1),
      FailureKind.notFound => 'Este item não existe mais.',
      FailureKind.storage => 'O eStudy não conseguiu usar os seus dados.',
    };
  }
  return 'Algo não funcionou.';
}
