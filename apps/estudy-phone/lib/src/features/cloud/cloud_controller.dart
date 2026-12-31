import 'dart:async';

import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';

import '../../bridge/api.dart';

import '../../shared/study.dart';
import 'drive.dart';

/// Em que pé está a sincronização.
sealed class CloudStage {
  const CloudStage();
}

class CloudOff extends CloudStage {
  const CloudOff();
}

class CloudWorking extends CloudStage {
  const CloudWorking();
}

/// A conta já tem dados de outro aparelho; falta a chave dele.
class CloudNeedsCode extends CloudStage {
  const CloudNeedsCode([this.problem]);

  /// Por que a chave digitada não serviu.
  final String? problem;
}

class CloudWaitsWifi extends CloudStage {
  const CloudWaitsWifi();
}

class CloudOn extends CloudStage {
  const CloudOn(this.at);

  /// Última troca; nula se ainda não houve nesta vez que o app abriu.
  final DateTime? at;
}

class CloudFailed extends CloudStage {
  const CloudFailed(this.message, {this.signIn = false});

  final String message;
  final bool signIn;
}

/// Troca os dados com os outros aparelhos pela pasta do eStudy no Drive.
///
/// Sem internet nada muda: o banco daqui vale, e a troca espera a próxima vez.
class CloudController extends ChangeNotifier with WidgetsBindingObserver {
  CloudController(this.study, {Drive Function(String token)? open}) : _open = open ?? Drive.new {
    WidgetsBinding.instance.addObserver(this);
    study.edits.addListener(_edited);
    unawaited(_begin());
  }

  static const _onlyWifi = 'only_wifi';

  /// Junta várias gravações seguidas em uma troca só.
  static const _afterEdit = Duration(seconds: 15);
  static const _every = Duration(minutes: 5);

  final Study study;
  final Drive Function(String token) _open;

  CloudStage stage = const CloudOff();
  bool wifiOnly = false;

  /// Última chave digitada, para corrigir em vez de digitar de novo.
  String typedCode = '';

  bool _linked = false;
  Timer? _timer;
  bool _again = false;
  bool _disposed = false;

  bool get linked => _linked;

  Core get _core => study.core;

  Future<void> _begin() async {
    try {
      _linked = await _core.cloudFileName() != null;
      if (!_linked || _disposed) return;
      wifiOnly = await study.device.flag(_onlyWifi);
      _show(const CloudOn(null));
      await sync();
    } on Object {
      // Sem a leitura do vínculo a tela Nuvem mostra "desligado" e deixa tentar.
      return;
    }
  }

  void _show(CloudStage next) {
    if (_disposed) return;
    stage = next;
    notifyListeners();
  }

  void _edited() {
    if (_linked) _schedule(_afterEdit);
  }

  void _schedule(Duration wait) {
    _timer?.cancel();
    if (!_disposed) _timer = Timer(wait, sync);
  }

  /// Entra na conta e começa a trocar, ou pede a chave se já há dados lá.
  Future<void> connect() => _work(ask: true, (drive) => _start(drive, null));

  /// Usa a chave digitada.
  Future<void> useCode(String code) => _work(ask: true, (drive) => _start(drive, code));

  Future<void> setWifiOnly({required bool value}) async {
    wifiOnly = value;
    notifyListeners();
    await study.device.setFlag(_onlyWifi, value: value);
    if (!value) await sync();
  }

  /// Esquece o vínculo; os dados continuam aqui e no Drive.
  Future<void> leave() async {
    await _core.cloudLeave();
    _timer?.cancel();
    _linked = false;
    _show(const CloudOff());
  }

  /// Troca agora. `asked` é a pessoa tocando no botão: vale mais que "só no Wi-Fi".
  Future<void> sync({bool asked = false}) async {
    if (!_linked) return;
    if (stage is CloudWorking) {
      _again = true;
      return;
    }
    // Antes da rede: mesmo sem internet, a hora do que mudou aqui fica certa.
    await _core.cloudNote().catchError((Object _) {});
    if (!asked && wifiOnly && await study.device.metered()) {
      return _show(const CloudWaitsWifi());
    }
    await _work(ask: asked, _exchange);
  }

  Future<void> _work(Future<void> Function(Drive drive) action, {required bool ask}) async {
    if (stage is CloudWorking) return;
    _timer?.cancel();
    _show(const CloudWorking());
    Drive? drive;
    try {
      drive = _open(await study.device.driveToken(ask: ask));
      await action(drive);
    } on Object catch (error) {
      _show(_failure(error));
    } finally {
      drive?.close();
    }
    if (_linked) _schedule(_again ? Duration.zero : _every);
    _again = false;
  }

  static CloudFailed _failure(Object error) => switch (error) {
    PlatformException(code: 'signed_out') || DriveProblem(refusal: Refusal.signedOut) =>
      CloudFailed(Refusal.signedOut.message, signIn: true),
    PlatformException(code: 'not_ready') => const CloudFailed(
      'O Google ainda não reconhece esta versão do eStudy',
      signIn: true,
    ),
    PlatformException() => CloudFailed(Refusal.offline.message),
    DriveProblem(:final refusal) => CloudFailed(refusal.message),
    _ => CloudFailed(explain(error)),
  };

  Future<void> _start(Drive drive, String? code) async {
    if (!_linked) {
      final sample = (await drive.list()).firstOrNull;
      if (sample != null && code == null) return _show(const CloudNeedsCode());
      final content = sample == null ? null : await drive.download(sample.id);
      try {
        await _core.cloudStart(code: code, sample: content);
      } on Failure catch (failure) {
        if (failure.kind != FailureKind.invalid) rethrow;
        return _show(CloudNeedsCode(explain(failure)));
      }
      _linked = true;
      await _core.cloudNote();
    }
    await _exchange(drive);
  }

  /// Lê os outros aparelhos e publica este.
  Future<void> _exchange(Drive drive) async {
    final files = await drive.list();
    var changed = false;
    for (final file in await _core.cloudNews(files: files)) {
      final content = await drive.download(file.id);
      try {
        changed = await _core.cloudReceive(file: file, content: content) || changed;
      } on Failure {
        // Um aparelho com problema não impede a troca com os outros.
        if (files.length <= 2) rethrow;
      }
    }
    final name = await _core.cloudFileName();
    final mine = files.where((file) => file.name == name).firstOrNull;
    final outgoing = await _core.cloudOutgoing(missing: mine == null);
    if (outgoing != null && name != null) {
      await drive.upload(id: mine?.id, name: name, content: outgoing.content);
      await _core.cloudSent(digest: outgoing.digest);
    }
    _show(CloudOn(study.clock()));
    if (changed && !_disposed) study.refresh();
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (!_linked) return;
    if (state == AppLifecycleState.resumed) {
      _schedule(const Duration(seconds: 1));
    } else if (state == AppLifecycleState.paused && (_timer?.isActive ?? false)) {
      // O Android costuma dar alguns segundos: aproveita para mandar o que acabou de mudar.
      _timer?.cancel();
      unawaited(sync());
    }
  }

  @override
  void dispose() {
    _disposed = true;
    WidgetsBinding.instance.removeObserver(this);
    study.edits.removeListener(_edited);
    _timer?.cancel();
    super.dispose();
  }
}
