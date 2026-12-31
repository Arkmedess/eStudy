const _weekdays = [
  'segunda-feira',
  'terça-feira',
  'quarta-feira',
  'quinta-feira',
  'sexta-feira',
  'sábado',
  'domingo',
];

const _months = [
  'janeiro',
  'fevereiro',
  'março',
  'abril',
  'maio',
  'junho',
  'julho',
  'agosto',
  'setembro',
  'outubro',
  'novembro',
  'dezembro',
];

/// `30 de dezembro`.
String dayAndMonth(DateTime day) => '${day.day} de ${_months[day.month - 1]}';

/// `quarta-feira`.
String weekday(DateTime day) => _weekdays[day.weekday - 1];

/// Dia de uma tarefa, contado a partir de hoje.
String relativeDay(int days, DateTime today) => switch (days) {
  -1 => 'ontem',
  0 => 'hoje',
  1 => 'amanhã',
  < 0 => 'há ${-days} dias',
  < 7 => weekday(DateTime(today.year, today.month, today.day + days)).split('-').first,
  _ => dayAndMonth(DateTime(today.year, today.month, today.day + days)),
};

/// `14:00` a partir do minuto do dia.
String clockTime(int minuteOfDay) =>
    '${'${minuteOfDay ~/ 60}'.padLeft(2, '0')}:${'${minuteOfDay % 60}'.padLeft(2, '0')}';

/// `45 min` ou `3 h 10`.
String duration(int minutes) => switch ((minutes ~/ 60, minutes % 60)) {
  (0, final rest) => '$rest min',
  (final hours, 0) => '$hours h',
  (final hours, final rest) => '$hours h ${'$rest'.padLeft(2, '0')}',
};

/// `há 3 min`, `há 2 h` ou o dia.
String ago(DateTime then, DateTime now) {
  final gone = now.difference(then);
  return switch (gone.inMinutes) {
    < 1 => 'agora há pouco',
    < 60 => 'há ${gone.inMinutes} min',
    < 1440 => 'há ${gone.inHours} h',
    _ => 'em ${dayAndMonth(then)}',
  };
}

/// `R$ 1.234,50` a partir de centavos.
String reais(int cents) {
  final whole = '${cents.abs() ~/ 100}'.replaceAllMapped(RegExp(r'\B(?=(\d{3})+$)'), (_) => '.');
  return '${cents < 0 ? '−' : ''}R\$ $whole,${'${cents.abs() % 100}'.padLeft(2, '0')}';
}
