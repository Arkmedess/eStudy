#!/usr/bin/env bash
set -euo pipefail

# Script padrão de validação completa e benchmark do eStudy.
# Uso:
#   bash scripts/bench_and_validate.sh            # Validação completa + RSS ao vivo (se houver display)
#   bash scripts/bench_and_validate.sh --ci       # Modo headless para CI (pula abertura de janela gráfica)
#   bash scripts/bench_and_validate.sh --quiet    # Saída enxuta para agentes (omite spam de compilação)
#   bash scripts/bench_and_validate.sh --quick    # Apenas fmt + clippy + test (pula build/bench release)

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

CI_MODE=false
QUIET_MODE=false
QUICK_MODE=false
for arg in "$@"; do
  case "$arg" in
    --ci) CI_MODE=true ;;
    --quiet|-q) QUIET_MODE=true ;;
    --quick) QUICK_MODE=true ;;
    *)
      echo "Uso: $0 [--ci] [--quiet] [--quick]" >&2
      exit 2
      ;;
  esac
done

MAX_IDLE_RSS_MIB=45
# Tetos de CPU, em % de um núcleo: parado, foco com som e tela refeita a cada quadro.
MAX_CPU_IDLE=2
MAX_CPU_FOCUS=6
MAX_CPU_POINTER=25
CPU_WINDOW=5
CHECK_TIMEOUT=180
BUILD_TIMEOUT=300
if [[ "$CI_MODE" == "true" ]]; then
  CHECK_TIMEOUT=600
  BUILD_TIMEOUT=1800
fi

run_step() {
  local label="$1"
  shift
  if [[ "$QUIET_MODE" == "false" ]]; then
    "$@"
    return
  fi
  local log_file
  log_file="$(mktemp)"
  if CARGO_TERM_PROGRESS_WHEN=never "$@" >"$log_file" 2>&1; then
    rm -f "$log_file"
    echo "[OK] ${label}"
  else
    local rc=$?
    echo "[FALHA] ${label} (ultimas 40 linhas):" >&2
    tail -n 40 "$log_file" >&2
    rm -f "$log_file"
    return "$rc"
  fi
}

cpu_ticks() {
  awk '{print $14 + $15}' "/proc/$1/stat"
}

# Uso de CPU de um processo já aberto, em % de um núcleo.
cpu_percent() {
  local before after
  before="$(cpu_ticks "$1")"
  sleep "$CPU_WINDOW"
  after="$(cpu_ticks "$1")"
  awk -v t="$((after - before))" -v hz="$(getconf CLK_TCK)" -v s="$CPU_WINDOW" \
    'BEGIN {printf "%.1f", t / hz / s * 100}'
}

check_cpu() {
  local label="$1" used="$2" max="$3"
  echo "CPU ${label}: ${used}% de um núcleo (teto: ${max}%)"
  if awk -v used="$used" -v max="$max" 'BEGIN {exit !(used > max)}'; then
    echo "ERRO: CPU ${label} acima do teto."
    return 1
  fi
}

# Abre o app em um cenário (`--medir`), espera assentar e mede.
cpu_of_scenario() {
  local dir="$SANDBOX_DIR/$1" pid used
  mkdir -p "$dir"
  ./target/release/estudy-desktop --data-dir "$dir/data" --medir "$1" >/dev/null 2>&1 &
  pid=$!
  sleep "${SETTLE:-3}"
  used="$(cpu_percent "$pid")"
  kill -TERM "$pid" 2>/dev/null || true
  wait "$pid" 2>/dev/null || true
  echo "$used"
}

# A mesma tela em Vulkan e em OpenGL, que atende computadores mais antigos.
check_opengl() {
  local backend
  for backend in vulkan gl; do
    if ! WGPU_BACKEND="$backend" timeout 40 ./target/release/estudy-desktop --screenshot "$SANDBOX_DIR/$backend.png" \
      --route home --size 1366x768 >/dev/null 2>&1; then
      echo "AVISO: sem captura em ${backend}; comparação entre OpenGL e Vulkan pulada."
      return
    fi
  done
  echo -n "OpenGL x Vulkan: "
  python3 scripts/compare_captures.py "$SANDBOX_DIR/vulkan.png" "$SANDBOX_DIR/gl.png"
}

echo "=================================================================="
echo "1. Formatação e Análise Estática (Zero Warnings)"
echo "=================================================================="
run_step "regras do projeto" python3 scripts/check_project_rules.py
run_step "testes dos scripts" python3 -m unittest discover -s scripts -p 'test_*.py'
run_step "cargo fmt --check" cargo fmt --all -- --check
if [[ "$QUIET_MODE" == "true" ]]; then
  run_step "cargo clippy --workspace" timeout "$CHECK_TIMEOUT" cargo clippy --workspace --all-targets -q --message-format=short -- -D warnings
else
  timeout "$CHECK_TIMEOUT" cargo clippy --workspace --all-targets -- -D warnings
fi
# O pacote publicado sai sem os dados de exemplo; esta é a mesma combinação.
run_step "clippy sem dados de exemplo" timeout "$CHECK_TIMEOUT" cargo clippy -p estudy-desktop --no-default-features -q --message-format=short -- -D warnings
# O app de celular compila os serviços sem a ligação com agentes.
run_step "clippy dos serviços para o celular" timeout "$CHECK_TIMEOUT" cargo clippy -p estudy-app -p estudy-bridge --no-default-features --all-targets -q --message-format=short -- -D warnings

echo ""
echo "=================================================================="
echo "2. Suíte Completa de Testes (Unitários, Integração e Doctests)"
echo "=================================================================="
if [[ "$QUIET_MODE" == "true" ]]; then
  run_step "cargo test --workspace --all-targets" timeout "$CHECK_TIMEOUT" cargo test --workspace --all-targets -q
  run_step "cargo test --workspace --doc" timeout "$CHECK_TIMEOUT" cargo test --workspace --doc -q
else
  timeout "$CHECK_TIMEOUT" cargo test --workspace --all-targets
  timeout "$CHECK_TIMEOUT" cargo test --workspace --doc
fi

if [[ "$QUICK_MODE" == "true" ]]; then
  echo ""
  echo "✅ Validação rápida (--quick) aprovada!"
  exit 0
fi

echo ""
echo "=================================================================="
echo "3. Compilação Release e Tamanho dos Binários"
echo "=================================================================="
if [[ "$QUIET_MODE" == "true" ]]; then
  run_step "cargo build --release" timeout "$BUILD_TIMEOUT" cargo build --release -q -p estudy-desktop -p estudy-preview
else
  timeout "$BUILD_TIMEOUT" cargo build --release -p estudy-desktop -p estudy-preview
  ls -lh target/release/estudy-desktop target/release/estudy-preview
fi

EXPECTED_VER="$(grep -E -m 1 '^version[[:space:]]*=[[:space:]]*"[^"]+"' Cargo.toml | sed -E 's/^version[[:space:]]*=[[:space:]]*"([^"]+)".*/\1/')"
CLI_VER_OUT="$(./target/release/estudy-desktop --version)"
if [[ "$CLI_VER_OUT" != "estudy-desktop ${EXPECTED_VER}" ]]; then
  echo "ERRO: --version retornou '${CLI_VER_OUT}', esperado 'estudy-desktop ${EXPECTED_VER}'."
  exit 1
fi
# Sem resposta própria, `--help` abriria o app com os dados de quem está validando.
if [[ "$(timeout 5 ./target/release/estudy-desktop --help --data-dir "$(mktemp -d)")" != *"Uso: estudy-desktop"* ]]; then
  echo "ERRO: --help não mostrou a ajuda."
  exit 1
fi
DESKTOP_BYTES="$(stat -c %s target/release/estudy-desktop)"
PREVIEW_BYTES="$(stat -c %s target/release/estudy-preview)"
DESKTOP_MIB="$(awk -v b="$DESKTOP_BYTES" 'BEGIN {printf "%.2f", b / (1024 * 1024)}')"
PREVIEW_MIB="$(awk -v b="$PREVIEW_BYTES" 'BEGIN {printf "%.2f", b / (1024 * 1024)}')"
echo "Versão CLI verificada: ${CLI_VER_OUT} | Binários: estudy-desktop=${DESKTOP_MIB} MiB, estudy-preview=${PREVIEW_MIB} MiB"

echo ""
echo "=================================================================="
echo "4. Benchmark em Release (Operações de Domínio/SQLite)"
echo "=================================================================="
if [[ "$QUIET_MODE" == "true" ]]; then
  run_step "cargo test --release --workspace" timeout "$BUILD_TIMEOUT" cargo test --release --workspace -q --no-fail-fast
else
  timeout "$BUILD_TIMEOUT" cargo test --release --workspace --no-fail-fast
fi

if [[ "$CI_MODE" == "false" ]] && { [[ -n "${WAYLAND_DISPLAY:-}" ]] || [[ -n "${DISPLAY:-}" ]]; }; then
  echo ""
  echo "=================================================================="
  echo "5. Medição ao Vivo de RAM, CPU e Logs Estruturados JSON"
  echo "=================================================================="
  SANDBOX_DIR="$(mktemp -d)"
  trap 'rm -rf "$SANDBOX_DIR"' EXIT
  mkdir -p "$SANDBOX_DIR/data"

  ./target/release/estudy-desktop --data-dir "$SANDBOX_DIR/data" >/dev/null 2>&1 &
  DESKTOP_PID=$!
  sleep 2

  if kill -0 "$DESKTOP_PID" 2>/dev/null; then
    RSS_KB="$(awk '/VmRSS:/ {print $2}' "/proc/$DESKTOP_PID/status")"
    ANON_KB="$(awk '/RssAnon:/ {print $2}' "/proc/$DESKTOP_PID/status")"
    HWM_KB="$(awk '/VmHWM:/ {print $2}' "/proc/$DESKTOP_PID/status")"
    THREADS="$(awk '/Threads:/ {print $2}' "/proc/$DESKTOP_PID/status")"
    CPU_TICKS="$(cpu_ticks "$DESKTOP_PID")"
    CLK_TCK="$(getconf CLK_TCK 2>/dev/null || echo 100)"
    CPU_MS="$(awk -v t="$CPU_TICKS" -v hz="$CLK_TCK" 'BEGIN {printf "%.0f", (t / hz) * 1000}')"
    sleep 1
    CPU_IDLE="$(cpu_percent "$DESKTOP_PID")"
    kill -TERM "$DESKTOP_PID" 2>/dev/null || true
    wait "$DESKTOP_PID" 2>/dev/null || true

    RSS_MIB="$(awk -v kb="$RSS_KB" 'BEGIN {printf "%.2f", kb / 1024}')"
    ANON_MIB="$(awk -v kb="${ANON_KB:-$RSS_KB}" 'BEGIN {printf "%.2f", kb / 1024}')"
    HWM_MIB="$(awk -v kb="$HWM_KB" 'BEGIN {printf "%.2f", kb / 1024}')"
  else
    echo "ERRO: estudy-desktop encerrou prematuramente."
    exit 1
  fi

  BOOT_MS="n/a"
  LOG_FILES=("$SANDBOX_DIR/data/cache/logs"/estudy.log*)
  if [[ -e "${LOG_FILES[0]}" ]]; then
    BOOT_MS_RAW="$(grep -o '"boot_ms":[0-9]*' "${LOG_FILES[0]}" | head -n 1 | cut -d: -f2 || true)"
    if [[ -n "$BOOT_MS_RAW" ]]; then
      BOOT_MS="${BOOT_MS_RAW} ms"
    fi
  fi

  echo "estudy-desktop -> RssAnon (privada): ${ANON_MIB} MiB | VmRSS (c/ driver GPU): ${RSS_MIB} MiB | VmHWM: ${HWM_MIB} MiB | CPU para abrir: ${CPU_MS} ms | Threads: ${THREADS} | Boot: ${BOOT_MS}"
  if awk -v anon="$ANON_MIB" -v max="$MAX_IDLE_RSS_MIB" 'BEGIN {exit !(anon > max)}'; then
    echo "ERRO: RssAnon privada (${ANON_MIB} MiB) excedeu o teto de ${MAX_IDLE_RSS_MIB} MiB."
    exit 1
  fi

  check_cpu "parado" "$CPU_IDLE" "$MAX_CPU_IDLE"
  check_cpu "com foco e som" "$(cpu_of_scenario foco)" "$MAX_CPU_FOCUS"
  check_cpu "com o ponteiro em movimento" "$(cpu_of_scenario movimento)" "$MAX_CPU_POINTER"
  # A paisagem só se mexe nos 5 segundos depois de abrir: mede dentro deles.
  for scene in recife carta fliperama aurora; do
    check_cpu "com a paisagem ${scene}" "$(SETTLE=1.5 CPU_WINDOW=3 cpu_of_scenario "$scene")" "$MAX_CPU_POINTER"
  done

  check_opengl

  echo "Roteiros de uso (cliques, banco e registro):"
  python3 scripts/run_flows.py --quiet --saida "$SANDBOX_DIR/roteiros"

  if [[ -e "${LOG_FILES[0]}" ]]; then
    echo "Log estruturado gerado em: ${LOG_FILES[0]}"
    head -n 3 "${LOG_FILES[0]}"
  else
    echo "AVISO: arquivo de log JSON não encontrado em $SANDBOX_DIR/data/cache/logs"
  fi
else
  echo ""
  echo "5. Medição de janela gráfica pulada (modo --ci ou sem DISPLAY/WAYLAND_DISPLAY)."
fi

echo ""
echo "✅ Validação completa e benchmark aprovados!"
