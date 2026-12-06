"""helm-topology: where the chart's daemon sits in a cluster.

Redraw of the former docs/diagrams/mmd/helm-topology.mmd, checked against
charts/perf-sentinel/ (values.yaml workload, service, serviceMonitor,
networkPolicy, ingress; templates/) and examples/helm/values-otel-collector.yaml,
with the sampling advice of docs/HELM-DEPLOYMENT.md.
"""
from lib import Fig

SLUG = "helm-topology"
TITLE = "Helm deployment topology"
DESC = ("Application pods send OTLP or Zipkin to the upstream OpenTelemetry Collector in the observability "
        "namespace, which exports OTLP gRPC on 4317 to Tempo for storage and to the perf-sentinel daemon this "
        "chart deploys behind a ClusterIP Service on 4317 and 4318; Prometheus scrapes its /metrics through the "
        "optional ServiceMonitor.")
W = 1040

TITLE_FR = "Topologie du déploiement Helm"
DESC_FR = ("Les pods applicatifs envoient de l'OTLP ou du Zipkin à l'OpenTelemetry Collector amont, dans le namespace "
           "observability. Il exporte en OTLP gRPC sur 4317 vers Tempo pour le stockage et vers le daemon "
           "perf-sentinel que ce chart déploie derrière un Service ClusterIP sur 4317 et 4318. Prometheus lit ses "
           "/metrics par le ServiceMonitor optionnel.")
# English label -> French label; `code` spans are never translated.
FR = {
    "Applications": "Applications",
    "their own namespaces": "dans leurs namespaces",
    "api-gateway": "api-gateway",
    "order-svc": "order-svc",
    "payment-svc": "payment-svc",
    "chat-svc": "chat-svc",
    "OTLP, Zipkin": "OTLP, Zipkin",
    "`observability` namespace": "namespace `observability`",
    "OTel Collector": "OTel Collector",
    "upstream `opentelemetry-collector` chart": "chart amont `opentelemetry-collector`",
    "receivers: OTLP `:4317`, `:4318`,": "récepteurs : OTLP `:4317`, `:4318`,",
    "Zipkin `:9411`; processor `batch`": "Zipkin `:9411` ; processeur `batch`",
    "exporters `otlp/tempo` and": "exportateurs `otlp/tempo` et",
    "`otlp/perf-sentinel`": "`otlp/perf-sentinel`",
    "OTLP gRPC 4317": "OTLP gRPC 4317",
    "This chart": "Ce chart",
    "`perf-sentinel watch`": "`perf-sentinel watch`",
    "`ClusterIP` Service: `:4317` OTLP gRPC,": "Service `ClusterIP` : `:4317` OTLP gRPC,",
    "`:4318` OTLP HTTP, `/metrics`, `/api/*`": "`:4318` OTLP HTTP, `/metrics`, `/api/*`",
    "`Deployment` by default,": "`Deployment` par défaut,",
    "or `StatefulSet`, `DaemonSet`": "ou `StatefulSet`, `DaemonSet`",
    "optional: `ServiceMonitor`, `PrometheusRule`,": "en option : `ServiceMonitor`, `PrometheusRule`,",
    "`NetworkPolicy`, `Ingress` (off by default)": "`NetworkPolicy`, `Ingress` (désactivé\npar défaut)",
    "`monitoring` namespace": "namespace `monitoring`",
    "Tempo": "Tempo",
    "trace storage": "stockage des traces",
    "Prometheus": "Prometheus",
    "scrapes `/metrics`": "collecte `/metrics`",
    "through the optional": "par le `ServiceMonitor`",
    "`ServiceMonitor`": "optionnel",
    "scrape": "collecte",
}
NOTE = ("If the collector samples, give perf-sentinel its own unsampled pipeline: the daemon cannot tell a kept "
        "trace from a whole one,",
        "so its counts would describe the sample. Sample on the Tempo branch only, which pays for storage.")
NOTE_FR = ("Si le collector échantillonne, donnez à perf-sentinel son propre pipeline non échantillonné : le daemon "
           "ne distingue pas une trace",
           "conservée d'une trace complète, et ses comptes décriraient l'échantillon. N'échantillonnez que la branche "
           "Tempo, qui paie le stockage.")


def draw(theme, prefix, lang="en"):
    f = Fig(theme, prefix, lang, FR)
    ax, aw = 32, 176
    bx, bw = 304, 376
    cx_, cw = 800, 208

    # Collector and daemon (examples/helm/values-otel-collector.yaml, values.yaml).
    col = f.node(bx + 20, 88, bw - 40, [
        ("name", "OTel Collector"), ("body", "upstream `opentelemetry-collector` chart"), ("gap", 2),
        ("body", "receivers: OTLP `:4317`, `:4318`,"), ("body", "Zipkin `:9411`; processor `batch`"),
        ("body", "exporters `otlp/tempo` and"), ("body", "`otlp/perf-sentinel`"),
    ])
    ps = f.node(bx + 20, col[1] + col[3] + 56, bw - 40, [
        ("tag", "This chart"), ("name", "`perf-sentinel watch`"), ("gap", 2),
        ("body", "`ClusterIP` Service: `:4317` OTLP gRPC,"), ("body", "`:4318` OTLP HTTP, `/metrics`, `/api/*`"),
        ("body", "`Deployment` by default,"), ("body", "or `StatefulSet`, `DaemonSet`"),
        ("gap", 4),
        ("body", "optional: `ServiceMonitor`, `PrometheusRule`,"), ("body", "`NetworkPolicy`, `Ingress` (off by default)"),
    ], kind="focal")
    zb = ps[1] + ps[3] + 24
    f.zone(bx, 24, bw, zb - 24, "`observability` namespace", None)

    # Applications, each in its own namespace.
    y = 88
    apps = []
    for name in ("api-gateway", "order-svc", "payment-svc", "chat-svc"):
        apps.append(f.node(ax + 20, y, aw - 40, [("name", name)]))
        y = apps[-1][1] + apps[-1][3] + 16
    f.zone(ax, 24, aw, y - 16 + 24 - 24, "Applications", "their own namespaces")

    # Tempo and Prometheus.
    tempo = f.node(cx_ + 20, col[1] + 24, cw - 40, [("name", "Tempo"), ("body", "trace storage")])
    prom = f.node(cx_ + 20, ps[1] + 24, cw - 40, [
        ("name", "Prometheus"), ("body", "scrapes `/metrics`"), ("body", "through the optional"),
        ("body", "`ServiceMonitor`")], kind="soft")
    # Only Tempo: the chart puts its ServiceMonitor in the release namespace
    # by default (templates/servicemonitor.yaml), Prometheus runs wherever it runs.
    f.zone(cx_, 24, cw, tempo[1] + tempo[3] + 24 - 24, "`monitoring` namespace", None)

    # Wires.
    am = col[1] + 40
    f.wire([(ax + aw, am), (bx + 20, am)])
    f.label((ax + aw + bx + 20) / 2, am - 14, "OTLP, Zipkin")
    tm = tempo[1] + tempo[3] / 2
    f.wire([(bx + bw - 20, tm), (cx_ + 20, tm)])
    f.label((bx + bw - 20 + cx_ + 20) / 2, tm - 14, "OTLP gRPC 4317")
    ccx = bx + bw / 2
    f.wire([(ccx, col[1] + col[3]), (ccx, ps[1])])
    f.label(ccx + 10, (col[1] + col[3] + ps[1]) / 2, "OTLP gRPC 4317", anchor="start", bg="zone")
    pm = prom[1] + prom[3] / 2
    f.wire([(cx_ + 20, pm), (bx + bw - 20, pm)], dashed=True)
    f.label((bx + bw - 20 + cx_ + 20) / 2, pm - 14, "scrape")

    ny = zb + 32
    for i, s in enumerate(NOTE if lang == "en" else NOTE_FR):
        f.text(ax, ny + 16 * i, s, "note", translated=True)
    H = ny + 16 + 24
    return f.svg(W, H, *((TITLE, DESC) if lang == "en" else (TITLE_FR, DESC_FR)))
