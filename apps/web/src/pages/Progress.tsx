import { Link } from 'react-router'
import { formatNumber } from '../features/challenges/format'
import { useProgress, type ProgressSummary } from '../features/progress/api'
import { METRIC_CARDS, formatPeriod } from '../features/progress/format'
import { PageTitle } from '../layout/PageTitle'

/** `/progression` : synthèse personnelle, sans comparaison (UX p.9, F5-R06). */
export function Progress() {
  const query = useProgress()

  return (
    <section aria-labelledby="titre-page">
      <PageTitle>Ma progression</PageTitle>
      {query.isPending && <p role="status">Chargement de votre progression…</p>}
      {query.isError && (
        <div role="alert" className="alert alert--error">
          <p>{query.error.message}</p>
          <button type="button" className="btn btn--secondary" onClick={() => void query.refetch()}>
            Réessayer
          </button>
        </div>
      )}
      {query.data && <Summary data={query.data} />}
    </section>
  )
}

function Summary({ data }: { data: ProgressSummary }) {
  return (
    <>
      <p>{formatPeriod(data.period)}</p>
      <ul className="tiles" aria-label="Indicateurs">
        {data.metrics.map((metric) => (
          <li key={metric.metricType} className="card">
            <h2 className="tile-title">{METRIC_CARDS[metric.metricType]}</h2>
            {metric.value === null ? (
              <p className="muted">Pas encore de donnée sur cette période.</p>
            ) : (
              <p className="tile-value">
                {formatNumber(metric.value)} {metric.unit}
              </p>
            )}
          </li>
        ))}
        <li className="card">
          <h2 className="tile-title">Objectifs actifs</h2>
          <p className="tile-value">{data.goals.active || 'Aucun'}</p>
        </li>
        <li className="card">
          <h2 className="tile-title">Défis actifs</h2>
          <p className="tile-value">{data.challenges.active || 'Aucun'}</p>
        </li>
      </ul>

      <div className="columns">
        <section className="card" aria-labelledby="titre-objectifs">
          <h2 id="titre-objectifs">Objectifs</h2>
          {data.goals.items.length === 0 && (
            <>
              <h3>Aucun objectif actif</h3>
              <p>Créez un objectif pour suivre votre avancée ici.</p>
              <Link to="/objectifs" className="tile-link">Créer un objectif</Link>
            </>
          )}
          {data.goals.items.map((goal) => (
            <div key={goal.goalId} className="participation">
              <h3>{goal.label}</h3>
              <p>
                {formatNumber(goal.currentValue)} / {formatNumber(goal.targetValue)} {goal.unit} (
                {goal.progressPercent} %)
              </p>
              <progress aria-label={`Progression : ${goal.label}`} value={goal.progressPercent} max={100} />
            </div>
          ))}
        </section>

        <section className="card" aria-labelledby="titre-defis">
          <h2 id="titre-defis">Défis</h2>
          {data.challenges.items.length === 0 && (
            <>
              <h3>Aucune participation en cours</h3>
              <p>Rejoignez un défi ouvert pour le suivre ici.</p>
              <Link to="/defis" className="tile-link">Voir les défis</Link>
            </>
          )}
          {data.challenges.items.map((challenge) => (
            <div key={challenge.challengeId} className="participation">
              <h3>
                <Link to={`/defis/${challenge.challengeId}`} className="tile-link">{challenge.title}</Link>
              </h3>
              <p>
                {formatNumber(challenge.myParticipation?.progressValue ?? 0)} {challenge.unit}
              </p>
            </div>
          ))}
        </section>
      </div>

      <p className="muted">Aucun classement entre salariés.</p>
    </>
  )
}
