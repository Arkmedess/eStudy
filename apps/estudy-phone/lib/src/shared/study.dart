import 'dart:async';

import 'package:flutter/foundation.dart';

import '../bridge/api.dart';
import '../bridge/api/shop.dart';
import 'device.dart';
import 'journal.dart';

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
  Study(this.core, {this.clock = DateTime.now, this.device = const Device()});

  final Core core;
  final Clock clock;
  final Device device;

  /// Sobe a cada gravação feita aqui; a sincronização espera por ela.
  final edits = ValueNotifier<int>(0);

  /// Tema, relógio e se a Loja aparece.
  final look = ValueNotifier(const LookView(theme: 'oliva', clock: 'marks', shopHidden: false));

  bool _disposed = false;

  /// Lê a aparência; se não der, fica a de antes.
  Future<void> readLook() async {
    try {
      final next = await core.look();
      if (!_disposed) look.value = next;
    } on Object catch (error, stack) {
      Journal.failure(error, stack);
    }
  }

  int get now => wallSeconds(clock());

  /// Grava e manda as telas lerem de novo.
  Future<void> change(Future<void> Function(Core core, int now) action) async {
    await action(core, now);
    saved();
  }

  /// Algo foi gravado neste aparelho.
  void saved() {
    edits.value++;
    refresh();
  }

  /// Relê tudo, por exemplo quando o app volta ao primeiro plano em outro dia.
  void refresh() {
    unawaited(readLook());
    notifyListeners();
  }

  @override
  void dispose() {
    _disposed = true;
    edits.dispose();
    look.dispose();
    super.dispose();
  }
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
