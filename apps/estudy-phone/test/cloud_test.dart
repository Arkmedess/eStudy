import 'dart:convert';
import 'dart:io';

import 'package:estudy_phone/src/bridge/api/cloud.dart';
import 'package:estudy_phone/src/features/cloud/cloud_controller.dart';
import 'package:estudy_phone/src/features/cloud/cloud_screen.dart';
import 'package:estudy_phone/src/features/cloud/drive.dart';
import 'package:estudy_phone/src/shared/study.dart';
import 'package:estudy_phone/src/theme/app_theme.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'fake_core.dart';

/// Um Drive de mentira neste computador, igual ao dos testes do desktop.
class _Server {
  _Server(this._http) {
    _http.listen(_answer);
  }

  static Future<_Server> start() async => _Server(await HttpServer.bind('127.0.0.1', 0));

  final HttpServer _http;
  final files = <String, (String, List<int>)>{};
  int status = 200;

  Drive open(String token) => Drive(token, base: Uri.parse('http://127.0.0.1:${_http.port}'));

  Future<void> _answer(HttpRequest request) async {
    final body = await request.fold(<int>[], (all, part) => all..addAll(part));
    final id = request.uri.pathSegments.last;
    request.response.statusCode = status;
    if (request.headers.value('authorization') != 'Bearer token') request.response.statusCode = 401;
    if (request.response.statusCode == 200) {
      request.response.add(switch (request.method) {
        'POST' => _create(body),
        'PATCH' => _write(id, body),
        _ when request.uri.queryParameters['alt'] == 'media' => files[id]!.$2,
        _ => _list(request.uri.queryParameters['spaces']),
      });
    }
    await request.response.close();
  }

  List<int> _create(List<int> body) {
    final about = jsonDecode(utf8.decode(body)) as Map<String, Object?>;
    expect(about['parents'], ['appDataFolder']);
    final id = 'novo${files.length}';
    files[id] = (about['name']! as String, []);
    return utf8.encode(jsonEncode({'id': id}));
  }

  List<int> _write(String id, List<int> body) {
    files[id] = (files[id]!.$1, body);
    return utf8.encode('{}');
  }

  List<int> _list(String? space) {
    expect(space, 'appDataFolder');
    return utf8.encode(
      jsonEncode({
        'files': [
          for (final MapEntry(key: id, value: (name, content)) in files.entries)
            {
              'id': id,
              'name': name,
              'size': '${content.length}',
              'md5Checksum': '${Object.hashAll(content)}',
            },
        ],
      }),
    );
  }
}

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();
  // O Flutter troca a rede por respostas 400 nos testes; aqui o servidor é de verdade.
  HttpOverrides.global = null;

  late _Server server;
  late FakeCore core;
  late FakeDevice device;
  late CloudController cloud;

  Future<void> begin({String? linkedAs}) async {
    server = await _Server.start();
    core = FakeCore()..cloudName = linkedAs;
    device = FakeDevice();
    cloud = CloudController(Study(core, device: device), open: server.open);
    addTearDown(cloud.dispose);
    await pumpEventQueue();
  }

  CloudPackage package(List<int> content) =>
      CloudPackage(content: Uint8List.fromList(content), digest: 'resumo');

  test('o primeiro aparelho cria a chave e publica o arquivo dele', () async {
    await begin();
    core.outgoing = package([1, 2, 3]);
    await cloud.connect();
    expect(core.calls, containsAllInOrder(['cloudStart null null', 'cloudOutgoing true']));
    expect(core.calls, contains('cloudSent resumo'));
    expect(server.files['novo0']!.$1, 'estudy-celular.bin');
    expect(server.files['novo0']!.$2, [1, 2, 3]);
    expect(cloud.stage, isA<CloudOn>());
  });

  test('com dados na conta, pede a chave antes de juntar', () async {
    await begin();
    server.files['pc'] = ('estudy-pc.bin', [7, 7]);
    await cloud.connect();
    expect(cloud.stage, isA<CloudNeedsCode>());
    expect(server.files, hasLength(1));

    core
      ..newsChange = true
      ..outgoing = package([4]);
    var refreshed = 0;
    cloud.study.addListener(() => refreshed++);
    await cloud.useCode('ABCD');
    expect(core.calls, containsAllInOrder(['cloudStart ABCD 2', 'cloudReceive estudy-pc.bin 2']));
    expect(server.files['novo1']!.$2, [4]);
    expect(refreshed, 1);
  });

  test('sem internet anota a hora e guarda tudo para depois', () async {
    await begin();
    await cloud.connect();
    core.calls.clear();
    server.status = 503;
    await cloud.sync();
    expect(core.calls, contains('cloudNote'));
    expect(cloud.stage, isA<CloudFailed>().having((s) => s.signIn, 'signIn', isFalse));
    expect(cloud.linked, isTrue);

    server.status = 401;
    await cloud.sync();
    expect(cloud.stage, isA<CloudFailed>().having((s) => s.signIn, 'signIn', isTrue));
  });

  test('só no Wi-Fi espera, menos quando a pessoa pede', () async {
    await begin();
    await cloud.connect();
    device.onPlan = true;
    await cloud.setWifiOnly(value: true);
    await cloud.sync();
    expect(cloud.stage, isA<CloudWaitsWifi>());
    await cloud.sync(asked: true);
    expect(cloud.stage, isA<CloudOn>());
  });

  test('versão que o Google não conhece explica, e não vincula', () async {
    await begin();
    device.refusal = PlatformException(code: 'not_ready');
    await cloud.connect();
    expect(cloud.stage, isA<CloudFailed>());
    expect(cloud.linked, isFalse);
  });

  testWidgets('a tela mostra o vínculo, a chave e desvincula', (tester) async {
    final core = FakeCore()..cloudName = 'estudy-celular.bin';
    final study = Study(core, device: FakeDevice()..refusal = PlatformException(code: 'offline'));
    final cloud = CloudController(study);
    await tester.pumpWidget(
      MaterialApp(
        theme: studyTheme(Brightness.light),
        home: Scaffold(
          body: CloudScreen(study: study, controller: cloud, ready: true),
        ),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.text('Sem internet agora'), findsOneWidget);
    await tester.tap(find.text('Chave de recuperação'));
    await tester.pumpAndSettle();
    expect(find.text('ABCD-EFGH'), findsOneWidget);
    await tester.tapAt(const Offset(10, 10));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Desvincular'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Desvincular').last);
    await tester.pumpAndSettle();
    expect(find.text('Entrar com o Google'), findsOneWidget);
    cloud.dispose();
  });
}
