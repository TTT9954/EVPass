import { useMemo, useState } from 'react'
import type { FormEvent, ReactNode } from 'react'
import {
  Activity,
  AlertCircle,
  ArrowLeft,
  BatteryCharging,
  CalendarDays,
  CheckCircle2,
  ChevronRight,
  Clock3,
  FileCheck2,
  FileText,
  Leaf,
  LayoutDashboard,
  MapPin,
  Plus,
  Search,
  ShieldCheck,
  UserRound,
  Wrench,
  X,
  Zap,
} from 'lucide-react'
import './App.css'

type BatteryStatus = 'Healthy' | 'Needs attention' | 'In service' | 'Retired'
type FilterStatus = 'All' | BatteryStatus
type Page = 'Overview' | 'Batteries' | 'Activity'

type Battery = {
  id: string
  name: string
  manufacturer: string
  chemistry: string
  capacity: number
  soh: number
  soc: number
  temperature: number
  status: BatteryStatus
  updated: string
  manufactureDate: string
  owner: string
}

type ActivityItem = {
  id: string
  title: string
  description: string
  time: string
  kind: 'success' | 'warning' | 'info'
}

const initialBatteries: Battery[] = [
  { id: 'EVB-000128', name: 'Long Range Pack', manufacturer: 'VoltEdge Motors', chemistry: 'NMC', capacity: 82, soh: 98, soc: 84, temperature: 28, status: 'Healthy', updated: '8 min ago', manufactureDate: '2025-04-18', owner: 'EVPass Demo Fleet' },
  { id: 'EVB-000127', name: 'Urban Drive Pack', manufacturer: 'GreenMotion', chemistry: 'LFP', capacity: 54, soh: 94, soc: 62, temperature: 27, status: 'Healthy', updated: '24 min ago', manufactureDate: '2025-02-06', owner: 'EVPass Demo Fleet' },
  { id: 'EVB-000126', name: 'Performance Pack', manufacturer: 'VoltEdge Motors', chemistry: 'NMC', capacity: 96, soh: 81, soc: 31, temperature: 36, status: 'Needs attention', updated: '42 min ago', manufactureDate: '2024-11-22', owner: 'EVPass Demo Fleet' },
  { id: 'EVB-000125', name: 'City Compact Pack', manufacturer: 'E-Motion', chemistry: 'LFP', capacity: 42, soh: 91, soc: 76, temperature: 29, status: 'In service', updated: '1 hour ago', manufactureDate: '2025-06-09', owner: 'EVPass Demo Fleet' },
  { id: 'EVB-000124', name: 'Touring Pack', manufacturer: 'GreenMotion', chemistry: 'NMC', capacity: 75, soh: 96, soc: 48, temperature: 26, status: 'Healthy', updated: '2 hours ago', manufactureDate: '2025-01-14', owner: 'EVPass Demo Fleet' },
]

const initialActivity: ActivityItem[] = [
  { id: 'a1', title: 'Battery health check completed', description: 'EVB-000128 · VoltEdge Motors', time: '8 min ago', kind: 'success' },
  { id: 'a2', title: 'Temperature alert', description: 'EVB-000126 · 36°C detected', time: '42 min ago', kind: 'warning' },
  { id: 'a3', title: 'Service record added', description: 'EVB-000125 · Authorized service center', time: '1 hour ago', kind: 'info' },
]

const filters: FilterStatus[] = ['All', 'Healthy', 'Needs attention', 'In service', 'Retired']

function StatusBadge({ status }: { status: BatteryStatus }) {
  const className = status === 'Healthy' ? 'healthy' : status === 'Needs attention' ? 'attention' : status === 'In service' ? 'service' : 'retired'
  return <span className={`status-badge ${className}`}><span className="status-dot" />{status}</span>
}

function MetricCard({ label, value, helper, icon, tone }: { label: string; value: number; helper: string; icon: ReactNode; tone: string }) {
  return (
    <article className="metric-card">
      <span className={`metric-icon ${tone}`}>{icon}</span>
      <div className="metric-copy">
        <span className="metric-label">{label}</span>
        <strong className="metric-value">{value}</strong>
        <span className="metric-helper">{helper}</span>
      </div>
    </article>
  )
}

function BatteryTable({ batteries, onSelect }: { batteries: Battery[]; onSelect: (battery: Battery) => void }) {
  if (batteries.length === 0) {
    return <div className="empty-state"><Search size={20} /><strong>No batteries found</strong><span>Try another search or status filter.</span></div>
  }

  return (
    <div className="table-scroll">
      <table className="battery-table">
        <thead>
          <tr>
            <th>Battery</th>
            <th>Manufacturer</th>
            <th>Capacity</th>
            <th>Health (SOH)</th>
            <th>Charge (SOC)</th>
            <th>Status</th>
          </tr>
        </thead>
        <tbody>
          {batteries.map((battery) => (
            <tr key={battery.id}>
              <td>
                <button className="battery-link" onClick={() => onSelect(battery)}>
                  <span className="battery-symbol"><BatteryCharging size={17} /></span>
                  <span><strong>{battery.id}</strong><small>{battery.name}</small></span>
                </button>
              </td>
              <td><span className="table-primary">{battery.manufacturer}</span><small className="table-secondary">{battery.chemistry}</small></td>
              <td className="capacity-value">{battery.capacity} kWh</td>
              <td>
                <div className="value-with-bar"><strong>{battery.soh}%</strong><span className="mini-bar"><i className={battery.soh < 85 ? 'bar-warning' : ''} style={{ width: `${battery.soh}%` }} /></span></div>
              </td>
              <td>
                <div className="value-with-bar"><strong>{battery.soc}%</strong><span className="mini-bar charge-bar"><i style={{ width: `${battery.soc}%` }} /></span></div>
              </td>
              <td><StatusBadge status={battery.status} /></td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  )
}

function AddBatteryDialog({ onClose, onAdd }: { onClose: () => void; onAdd: (battery: Battery) => void }) {
  const [id, setId] = useState('')
  const [name, setName] = useState('')
  const [manufacturer, setManufacturer] = useState('')
  const [capacity, setCapacity] = useState('')
  const [chemistry, setChemistry] = useState('LFP')

  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    onAdd({
      id: id.trim().toUpperCase(),
      name: name.trim(),
      manufacturer: manufacturer.trim(),
      chemistry,
      capacity: Number(capacity),
      soh: 100,
      soc: 100,
      temperature: 25,
      status: 'Healthy',
      updated: 'Just now',
      manufactureDate: new Date().toISOString().slice(0, 10),
      owner: 'EVPass Demo Fleet',
    })
  }

  return (
    <div className="dialog-backdrop" onMouseDown={(event) => { if (event.target === event.currentTarget) onClose() }}>
      <section className="dialog" role="dialog" aria-modal="true" aria-labelledby="add-title">
        <div className="dialog-heading"><div><span className="eyebrow">BATTERY RECORD</span><h2 id="add-title">Add a battery</h2><p>Enter the basic details to add a demo record.</p></div><button className="icon-button" onClick={onClose} aria-label="Close"><X size={19} /></button></div>
        <form onSubmit={submit} className="dialog-form">
          <label>Battery ID<input required value={id} onChange={(event) => setId(event.target.value)} placeholder="e.g. EVB-000129" /></label>
          <label>Battery name<input required value={name} onChange={(event) => setName(event.target.value)} placeholder="e.g. Long Range Pack" /></label>
          <label>Manufacturer<input required value={manufacturer} onChange={(event) => setManufacturer(event.target.value)} placeholder="Manufacturer name" /></label>
          <div className="form-two-columns">
            <label>Capacity (kWh)<input required type="number" min="1" value={capacity} onChange={(event) => setCapacity(event.target.value)} placeholder="82" /></label>
            <label>Chemistry<select value={chemistry} onChange={(event) => setChemistry(event.target.value)}><option>LFP</option><option>NMC</option><option>NCA</option><option>LMO</option><option>Other</option></select></label>
          </div>
          <p className="demo-note"><ShieldCheck size={15} /> This adds a local demo record only. It does not register a battery on CKB.</p>
          <div className="dialog-actions"><button type="button" className="button button-secondary" onClick={onClose}>Cancel</button><button type="submit" className="button button-primary"><Plus size={16} /> Add battery</button></div>
        </form>
      </section>
    </div>
  )
}

function InfoItem({ label, value }: { label: string; value: string }) {
  return <div className="passport-info-item"><span>{label}</span><strong>{value}</strong></div>
}

function BatteryPassportPage({ battery, onBack }: { battery: Battery; onBack: () => void }) {
  const timeline = [
    { title: 'Battery registered', description: `${battery.manufacturer} · Initial identity record`, date: battery.manufactureDate, icon: <FileCheck2 size={16} />, kind: 'success' },
    { title: 'Added to fleet workspace', description: `${battery.owner} · Demo record`, date: '2025-07-01', icon: <UserRound size={16} />, kind: 'info' },
    { title: battery.status === 'In service' ? 'Service in progress' : 'Latest health check', description: battery.status === 'In service' ? 'Maintenance status shown in sample data' : `SOH ${battery.soh}% · SOC ${battery.soc}%`, date: battery.updated, icon: battery.status === 'In service' ? <Wrench size={16} /> : <Activity size={16} />, kind: battery.status === 'Needs attention' ? 'warning' : 'success' },
  ]

  return (
    <div className="passport-page">
      <div className="passport-back-row">
        <button className="back-button" onClick={onBack}><ArrowLeft size={16} /> Back to batteries</button>
        <span className="demo-pill"><span /> Demo record</span>
      </div>

      <section className="passport-hero panel">
        <div className="passport-hero-main">
          <span className="passport-battery-icon"><BatteryCharging size={25} /></span>
          <div className="passport-title-copy">
            <div className="eyebrow">DIGITAL BATTERY PASSPORT</div>
            <h1>{battery.id}</h1>
            <p>{battery.name} <span>·</span> {battery.manufacturer}</p>
            <div className="passport-tags"><StatusBadge status={battery.status} /><span className="passport-demo-tag"><ShieldCheck size={13} /> Sample information</span></div>
          </div>
        </div>
        <div className="passport-hero-actions">
          <span className="passport-updated">Updated {battery.updated}</span>
        </div>
      </section>

      <section className="passport-health-grid" aria-label="Battery health summary">
        <article className="passport-health-card">
          <span className="passport-health-icon green"><Activity size={17} /></span>
          <div><span>State of health</span><strong>{battery.soh}%</strong><small>SOH</small></div>
          <div className="passport-progress"><i style={{ width: `${battery.soh}%` }} /></div>
        </article>
        <article className="passport-health-card">
          <span className="passport-health-icon blue"><BatteryCharging size={17} /></span>
          <div><span>State of charge</span><strong>{battery.soc}%</strong><small>SOC</small></div>
          <div className="passport-progress blue-progress"><i style={{ width: `${battery.soc}%` }} /></div>
        </article>
        <article className="passport-health-card">
          <span className="passport-health-icon amber"><Zap size={17} /></span>
          <div><span>Rated capacity</span><strong>{battery.capacity} <small>kWh</small></strong><small>Nominal</small></div>
        </article>
        <article className="passport-health-card">
          <span className="passport-health-icon violet"><Activity size={17} /></span>
          <div><span>Temperature</span><strong>{battery.temperature}°C</strong><small>Latest sample</small></div>
        </article>
      </section>

      <div className="passport-content-grid">
        <div className="passport-main-column">
          <section className="panel passport-panel">
            <div className="panel-heading"><div><h2>Battery identity</h2><p>Core information about this battery.</p></div><FileCheck2 size={18} className="soft-green-icon" /></div>
            <div className="passport-info-grid">
              <InfoItem label="Battery ID" value={battery.id} />
              <InfoItem label="Manufacturer" value={battery.manufacturer} />
              <InfoItem label="Battery model" value={battery.name} />
              <InfoItem label="Chemistry" value={battery.chemistry} />
              <InfoItem label="Manufacture date" value={battery.manufactureDate} />
              <InfoItem label="Certificate hash" value="Not added in demo" />
            </div>
          </section>

          <section className="panel passport-panel">
            <div className="panel-heading"><div><h2>Ownership</h2><p>Current recorded holder in this workspace.</p></div><UserRound size={18} className="soft-green-icon" /></div>
            <div className="passport-owner-row">
              <span className="passport-owner-avatar"><UserRound size={19} /></span>
              <div><strong>{battery.owner}</strong><span>Current demo owner</span></div>
              <span className="owner-state"><i /> Current</span>
            </div>
            <p className="passport-hint">Ownership transfer history will appear here when authorized transfers are connected.</p>
          </section>

          <section className="panel passport-panel">
            <div className="panel-heading"><div><h2>Lifecycle history</h2><p>Key events recorded for this sample battery.</p></div><Clock3 size={18} className="soft-green-icon" /></div>
            <div className="passport-timeline">
              {timeline.map((event, index) => (
                <article className="passport-timeline-item" key={`${event.title}-${index}`}>
                  <span className={`timeline-icon ${event.kind}`}>{event.icon}</span>
                  <div className="timeline-copy"><strong>{event.title}</strong><p>{event.description}</p><small><CalendarDays size={12} /> {event.date}</small></div>
                </article>
              ))}
            </div>
            <p className="passport-hint">Illustrative lifecycle entries only. No on-chain events have been retrieved.</p>
          </section>
        </div>

        <aside className="passport-side-column">
          <section className="panel passport-panel">
            <div className="panel-heading"><div><h2>Specifications</h2><p>Battery pack details.</p></div><BatteryCharging size={18} className="soft-green-icon" /></div>
            <div className="passport-spec-list">
              <div><span>Rated energy</span><strong>{battery.capacity} kWh</strong></div>
              <div><span>Chemistry</span><strong>{battery.chemistry}</strong></div>
              <div><span>Current status</span><StatusBadge status={battery.status} /></div>
              <div><span>Manufacturer</span><strong>{battery.manufacturer}</strong></div>
            </div>
          </section>

          <section className="passport-chain-card">
            <div className="chain-card-heading"><span><ShieldCheck size={18} /></span><div><strong>CKB verification</strong><small>Blockchain status</small></div></div>
            <span className="chain-status"><i /> Not connected</span>
            <p>This passport is using sample data. Battery Identity, Registry and Passport Cell verification will appear here after CKB integration.</p>
            <div className="chain-divider" />
            <div className="chain-record-row"><span>Identity Cell</span><strong>Not deployed</strong></div>
            <div className="chain-record-row"><span>Registry record</span><strong>Demo only</strong></div>
            <div className="chain-record-row"><span>Passport Cell</span><strong>Not deployed</strong></div>
          </section>

          <section className="passport-help-card">
            <MapPin size={17} />
            <div><strong>Battery information</strong><p>Specifications and health values shown here are illustrative and are not live BMS measurements.</p></div>
          </section>
        </aside>
      </div>

      <footer className="page-footer"><span>EVPass · Digital battery passport</span><span><span className="footer-dot" /> Demo data — not yet verified on CKB</span></footer>
    </div>
  )
}

function ActivityList({ items }: { items: ActivityItem[] }) {
  return (
    <div className="activity-list">
      {items.map((item) => (
        <article className="activity-item" key={item.id}>
          <span className={`activity-icon ${item.kind}`}>{item.kind === 'success' ? <CheckCircle2 size={17} /> : item.kind === 'warning' ? <AlertCircle size={17} /> : <FileText size={17} />}</span>
          <div className="activity-content"><strong>{item.title}</strong><p>{item.description}</p><small>{item.time}</small></div>
        </article>
      ))}
    </div>
  )
}

export default function App() {
  const [page, setPage] = useState<Page>('Overview')
  const [batteries, setBatteries] = useState(initialBatteries)
  const [activities, setActivities] = useState(initialActivity)
  const [query, setQuery] = useState('')
  const [filter, setFilter] = useState<FilterStatus>('All')
  const [showAddDialog, setShowAddDialog] = useState(false)
  const [selectedBattery, setSelectedBattery] = useState<Battery | null>(null)
  const [toast, setToast] = useState('')

  const filteredBatteries = useMemo(() => batteries.filter((battery) => {
    const value = query.toLowerCase().trim()
    const matchesQuery = !value || [battery.id, battery.name, battery.manufacturer, battery.chemistry].some((field) => field.toLowerCase().includes(value))
    return matchesQuery && (filter === 'All' || battery.status === filter)
  }), [batteries, filter, query])

  const healthyCount = batteries.filter((battery) => battery.status === 'Healthy').length
  const attentionCount = batteries.filter((battery) => battery.status === 'Needs attention').length
  const serviceCount = batteries.filter((battery) => battery.status === 'In service').length
  const retiredCount = batteries.filter((battery) => battery.status === 'Retired').length
  const averageSoh = batteries.length ? Math.round(batteries.reduce((sum, battery) => sum + battery.soh, 0) / batteries.length) : 0

  function notify(message: string) {
    setToast(message)
    window.setTimeout(() => setToast(''), 2800)
  }

  function addBattery(battery: Battery) {
    if (batteries.some((item) => item.id.toLowerCase() === battery.id.toLowerCase())) {
      notify('That Battery ID already exists in this demo workspace.')
      return
    }
    setBatteries((current) => [battery, ...current])
    setActivities((current) => [{ id: `a-${Date.now()}`, title: 'Battery added to workspace', description: `${battery.id} · ${battery.manufacturer}`, time: 'Just now', kind: 'success' }, ...current])
    setShowAddDialog(false)
    setSelectedBattery(null)
    setPage('Batteries')
    setFilter('All')
    setQuery('')
    notify(`${battery.id} added to the demo workspace.`)
  }

  const pageDescription: Record<Page, string> = {
    Overview: 'A simple view of your battery fleet and its current condition.',
    Batteries: 'Find a battery and review its key information.',
    Activity: 'Recent checks, service updates and battery events.',
  }

  return (
    <div className="app-shell">
      <aside className="sidebar">
        <a className="brand" href="#overview" onClick={(event) => { event.preventDefault(); setSelectedBattery(null); setPage('Overview') }}>
          <span className="brand-mark"><Zap size={19} fill="currentColor" /></span>
          <span>EVPass<small>BATTERY PASSPORT</small></span>
        </a>

        <div className="workspace-label">WORKSPACE</div>
        <nav className="main-nav" aria-label="Main navigation">
          <button className={page === 'Overview' ? 'nav-item active' : 'nav-item'} onClick={() => { setSelectedBattery(null); setPage('Overview') }}><LayoutDashboard size={18} /><span>Overview</span></button>
          <button className={page === 'Batteries' ? 'nav-item active' : 'nav-item'} onClick={() => { setSelectedBattery(null); setPage('Batteries') }}><BatteryCharging size={18} /><span>Batteries</span><span className="nav-count">{batteries.length}</span></button>
          <button className={page === 'Activity' ? 'nav-item active' : 'nav-item'} onClick={() => { setSelectedBattery(null); setPage('Activity') }}><Clock3 size={18} /><span>Activity</span></button>
        </nav>

        <div className="sidebar-bottom">
          <div className="network-indicator"><span className="network-dot" /><span><strong>Demo workspace</strong><small>CKB not connected</small></span></div>
          <div className="user-profile"><span className="user-avatar">A</span><span><strong>Alex Lee</strong><small>Fleet administrator</small></span></div>
        </div>
      </aside>

      <main className="main-area">
        <header className="topbar">
          <div><span className="topbar-label">EVPass workspace</span><span className="topbar-separator">/</span><strong>{selectedBattery ? `Batteries / ${selectedBattery.id}` : page}</strong></div>
          <div className="topbar-right"><span className="demo-pill"><span /> Demo data</span><button className="button button-primary" onClick={() => setShowAddDialog(true)}><Plus size={16} /> Add battery</button></div>
        </header>

        <div className="page-content">
          {selectedBattery ? (
            <BatteryPassportPage battery={selectedBattery} onBack={() => setSelectedBattery(null)} />
          ) : (
            <>
          <div className="page-heading">
            <div><div className="eyebrow">{new Date().toLocaleDateString('en-US', { weekday: 'long', month: 'long', day: 'numeric' })}</div><h1>{page === 'Overview' ? 'Your battery fleet' : page}</h1><p>{pageDescription[page]}</p></div>
          </div>

          {page !== 'Activity' && (
            <section className="metrics-grid" aria-label="Battery summary">
              <MetricCard label="Total batteries" value={batteries.length} helper="In this workspace" icon={<BatteryCharging size={19} />} tone="mint" />
              <MetricCard label="Healthy" value={healthyCount} helper="Operating normally" icon={<CheckCircle2 size={19} />} tone="green" />
              <MetricCard label="Needs attention" value={attentionCount} helper="Review recommended" icon={<AlertCircle size={19} />} tone="amber" />
              <MetricCard label="In service" value={serviceCount} helper="Being maintained" icon={<WrenchIcon />} tone="blue" />
            </section>
          )}

          {page === 'Overview' && (
            <div className="overview-grid">
              <section className="panel batteries-panel">
                <div className="panel-heading"><div><h2>Battery overview</h2><p>Key health and charge information at a glance.</p></div><button className="text-button" onClick={() => { setSelectedBattery(null); setPage('Batteries') }}>View all <ChevronRight size={15} /></button></div>
                <BatteryTable batteries={filteredBatteries.slice(0, 5)} onSelect={setSelectedBattery} />
                <div className="panel-footnote">Showing {Math.min(filteredBatteries.length, 5)} of {batteries.length} demo batteries</div>
              </section>

              <aside className="side-column">
                <section className="panel health-panel">
                  <div className="panel-heading compact"><div><h2>Fleet health</h2><p>Average state of health</p></div><Leaf size={18} className="soft-green-icon" /></div>
                  <div className="average-health"><strong>{averageSoh}%</strong><span>Average SOH</span></div>
                  <div className="health-bar"><i style={{ width: `${averageSoh}%` }} /></div>
                  <div className="health-breakdown"><span><i className="legend-dot healthy-dot" />Healthy <strong>{healthyCount}</strong></span><span><i className="legend-dot attention-dot" />Attention <strong>{attentionCount}</strong></span><span><i className="legend-dot service-dot" />In service <strong>{serviceCount}</strong></span>{retiredCount > 0 && <span><i className="legend-dot retired-dot" />Retired <strong>{retiredCount}</strong></span>}</div>
                </section>

                <section className="panel activity-panel">
                  <div className="panel-heading compact"><div><h2>Recent activity</h2><p>Latest battery updates</p></div><button className="text-button" onClick={() => { setSelectedBattery(null); setPage('Activity') }}>View all <ChevronRight size={15} /></button></div>
                  <ActivityList items={activities.slice(0, 3)} />
                </section>

                <section className="connection-note"><span><ShieldCheck size={17} /></span><div><strong>Blockchain connection</strong><p>Demo mode. CKB Testnet verification will be available after integration.</p></div></section>
              </aside>
            </div>
          )}

          {page === 'Batteries' && (
            <section className="panel full-panel">
              <div className="panel-heading inventory-heading"><div><h2>All batteries</h2><p>{batteries.length} battery records in this workspace</p></div><label className="search-box"><Search size={16} /><input value={query} onChange={(event) => setQuery(event.target.value)} placeholder="Search ID, name or manufacturer" /></label></div>
              <div className="filter-row" aria-label="Filter by battery status">{filters.map((item) => <button key={item} className={filter === item ? 'filter-chip selected' : 'filter-chip'} onClick={() => setFilter(item)}>{item}{item === 'All' && <span>{batteries.length}</span>}</button>)}</div>
              <BatteryTable batteries={filteredBatteries} onSelect={setSelectedBattery} />
              <div className="panel-footnote">Showing {filteredBatteries.length} of {batteries.length} demo batteries</div>
            </section>
          )}

          {page === 'Activity' && (
            <div className="activity-page-grid">
              <section className="panel activity-page-panel"><div className="panel-heading"><div><h2>Recent activity</h2><p>Updates from battery checks and service events.</p></div><Activity size={19} className="soft-green-icon" /></div><ActivityList items={activities} /></section>
              <section className="panel activity-summary"><div className="panel-heading"><div><h2>At a glance</h2><p>Current workspace totals</p></div></div><div className="summary-row"><span>Total batteries</span><strong>{batteries.length}</strong></div><div className="summary-row"><span>Average SOH</span><strong>{averageSoh}%</strong></div><div className="summary-row"><span>Needs attention</span><strong>{attentionCount}</strong></div><div className="summary-row"><span>In service</span><strong>{serviceCount}</strong></div><p className="summary-note"><ShieldCheck size={15} /> All activity shown here is illustrative demo data.</p></section>
            </div>
          )}

          <footer className="page-footer"><span>EVPass · Digital battery passport</span><span><span className="footer-dot" /> Demo data — not yet verified on CKB</span></footer>
            </>
          )}
        </div>
      </main>

      {showAddDialog && <AddBatteryDialog onClose={() => setShowAddDialog(false)} onAdd={addBattery} />}
      {toast && <div className="toast" role="status"><CheckCircle2 size={17} />{toast}</div>}
    </div>
  )
}

function WrenchIcon() {
  return <Activity size={19} />
}
