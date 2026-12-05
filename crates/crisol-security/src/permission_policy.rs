use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

use crisol_orm::sql::SqlFragment;
use crisol_orm::{
    AccessFuture, AccessPolicy, AccessRule, ApprovalCondition, Environment, FieldAccess,
    FieldAttachments, OrmError,
};

use crate::{
    AttachmentRule, FieldAccessLoader, GrantCompiler, GrantLoader, GrantRow, GrantValidator,
    ModelPermissions, PermissionEngine, PermissionSubject, PredicateAlgebra, SecurityError,
    UserContextLoader,
};

/// The access policy of one user for one request. Rules come from the
/// engine's shared cache; once the request changes permissions it compiles
/// them again from its own transaction and keeps them to itself.
pub struct PermissionPolicy {
    engine: Arc<PermissionEngine>,
    subject: PermissionSubject,
    /// Set once this request changed permissions: its rules are private.
    changed: Mutex<Option<HashMap<String, Arc<ModelPermissions>>>>,
}

/// The future of a rule compilation, boxed for the related scope recursion.
type RuleFuture<'a> =
    Pin<Box<dyn Future<Output = Result<Arc<AccessRule>, SecurityError>> + Send + 'a>>;

/// What one grant contributes to a rule.
struct GrantPredicate {
    strict: SqlFragment,
    relaxed: SqlFragment,
    approvals: Vec<ApprovalCondition>,
}

impl PermissionPolicy {
    /// Models whose changes alter compiled permissions; base's change
    /// observer grows the permission generation when they change.
    pub const WATCHED_MODELS: [&'static str; 7] = [
        "res.groups",
        "res.users",
        "crisol.grant",
        "crisol.condition",
        "crisol.field.access",
        "crisol.delegation",
        "crisol.team",
    ];
    /// Models whose records are validated after every change.
    pub const VALIDATED_MODELS: [&'static str; 3] =
        ["crisol.grant", "crisol.condition", "crisol.field.access"];
    /// How many related scopes a rule may follow.
    pub const MAX_DEPTH: usize = 4;

    pub fn new(engine: Arc<PermissionEngine>, subject: PermissionSubject) -> Self {
        Self {
            engine,
            subject,
            changed: Mutex::new(None),
        }
    }

    pub fn subject(&self) -> &PermissionSubject {
        &self.subject
    }

    /// The grants and field access of a model for this subject.
    pub async fn model_permissions(
        &self,
        environment: &mut Environment,
        model: &str,
    ) -> Result<Arc<ModelPermissions>, SecurityError> {
        let key = self.subject.cache_key(model);
        if let Some(found) = self.cached(&key) {
            return Ok(found);
        }
        environment.registry().model(model)?;
        let grants = GrantLoader::for_subject(environment, model, &self.subject).await?;
        let field_access = FieldAccessLoader::load(environment, model, &self.subject).await?;
        let permissions = Arc::new(ModelPermissions::new(grants, field_access));
        self.store(key, permissions.clone());
        Ok(permissions)
    }

    fn cached(&self, key: &str) -> Option<Arc<ModelPermissions>> {
        match self.changed.lock().ok()?.as_ref() {
            Some(private) => private.get(key).cloned(),
            None => self.engine.cache.get(self.subject.generation, key),
        }
    }

    fn store(&self, key: String, permissions: Arc<ModelPermissions>) {
        let Ok(mut changed) = self.changed.lock() else {
            return;
        };
        match changed.as_mut() {
            Some(private) => {
                private.insert(key, permissions);
            }
            None => self
                .engine
                .cache
                .store(self.subject.generation, key, permissions),
        }
    }

    /// The rule of an operation, compiled once per subject and generation.
    pub fn rule_at<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        operation: &'a str,
        depth: usize,
    ) -> RuleFuture<'a> {
        Box::pin(async move {
            let permissions = self.model_permissions(environment, model).await?;
            if let Some(rule) = permissions.rule(operation) {
                return Ok(rule);
            }
            let mut rule = self
                .compile(environment, model, operation, &permissions.grants, depth)
                .await?;
            if model == FieldAttachments::MODEL && rule.allowed {
                let attachments =
                    AttachmentRule::predicate(self, environment, operation, depth).await?;
                let restrict = |predicate: Option<SqlFragment>| {
                    Some(match predicate {
                        Some(predicate) => PredicateAlgebra::all(&[predicate, attachments.clone()]),
                        None => attachments.clone(),
                    })
                };
                rule.predicate = restrict(rule.predicate.take());
                if rule.relaxed.is_some() {
                    rule.relaxed = restrict(rule.relaxed.take());
                }
            }
            let rule = Arc::new(rule);
            permissions.store_rule(operation, rule.clone());
            Ok(rule)
        })
    }

    /// Grants are ORed, restrictions ANDed, prohibitions ANDed negated.
    pub async fn compile(
        &self,
        environment: &mut Environment,
        model: &str,
        operation: &str,
        grants: &[GrantRow],
        depth: usize,
    ) -> Result<AccessRule, SecurityError> {
        let relevant: Vec<&GrantRow> = grants
            .iter()
            .filter(|grant| grant.covers(operation))
            .collect();
        let allows: Vec<&GrantRow> = relevant
            .iter()
            .copied()
            .filter(|grant| grant.effect == GrantRow::ALLOW)
            .collect();
        if allows.is_empty() || relevant.iter().any(|grant| grant.denies_everything()) {
            return Ok(AccessRule::denied(model, operation));
        }
        let mut strict = Vec::new();
        let mut relaxed = Vec::new();
        let mut approval_conditions = Vec::new();
        for grant in &allows {
            let Some(predicate) = self
                .grant_predicate(environment, model, operation, grant, depth)
                .await?
            else {
                continue;
            };
            strict.push(predicate.strict);
            relaxed.push(predicate.relaxed);
            approval_conditions.extend(predicate.approvals);
        }
        let mut restrictions = Vec::new();
        let mut prohibitions = Vec::new();
        for grant in relevant
            .iter()
            .filter(|grant| grant.effect != GrantRow::ALLOW)
        {
            let Some(predicate) = self
                .grant_predicate(environment, model, operation, grant, depth)
                .await?
            else {
                continue;
            };
            if grant.effect == GrantRow::DENY {
                prohibitions.push(predicate.strict);
            } else {
                restrictions.push(predicate.strict);
            }
        }
        let limits = [
            PredicateAlgebra::all(&restrictions),
            PredicateAlgebra::not(&PredicateAlgebra::any(&prohibitions)),
        ];
        let combine = |granted: &[SqlFragment]| {
            let mut parts = vec![PredicateAlgebra::any(granted)];
            parts.extend(limits.iter().cloned());
            PredicateAlgebra::all(&parts)
        };
        let predicate = combine(&strict);
        let relaxed = (!approval_conditions.is_empty()).then(|| combine(&relaxed));
        Ok(AccessRule {
            model: model.to_owned(),
            operation: operation.to_owned(),
            allowed: !predicate.is_false() || relaxed.is_some(),
            predicate: Some(predicate),
            relaxed,
            approval_conditions,
        })
    }

    /// The records one grant covers for an operation; `None` when a grant
    /// for every model (`*`) does not fit this one.
    async fn grant_predicate(
        &self,
        environment: &mut Environment,
        model: &str,
        operation: &str,
        grant: &GrantRow,
        depth: usize,
    ) -> Result<Option<GrantPredicate>, SecurityError> {
        let compiled = self
            .compile_grant(environment, model, operation, grant, depth)
            .await;
        match compiled {
            Err(_) if grant.model != model => Ok(None),
            other => other.map(Some),
        }
    }

    async fn compile_grant(
        &self,
        environment: &mut Environment,
        model: &str,
        operation: &str,
        grant: &GrantRow,
        depth: usize,
    ) -> Result<GrantPredicate, SecurityError> {
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let scope = if grant.scope == GrantCompiler::RELATED_SCOPE {
            let (comodel, field) = GrantCompiler::related_comodel(schema, grant)?;
            if depth >= Self::MAX_DEPTH {
                SqlFragment::constant(false)
            } else {
                let parent = self
                    .rule_at(
                        environment,
                        comodel,
                        GrantCompiler::parent_operation(operation),
                        depth + 1,
                    )
                    .await?;
                GrantCompiler::related(schema, registry.model(comodel)?, &field, &parent)?
            }
        } else {
            GrantCompiler::scope(schema, grant, &self.subject)?
        };
        let domain =
            GrantCompiler::domain(environment, schema, grant.domain.as_deref(), &self.subject)
                .await?;
        let mut denials = Vec::new();
        let mut approvals = Vec::new();
        for condition in grant.conditions_for(operation) {
            let predicate =
                GrantCompiler::domain(environment, schema, Some(&condition.rule), &self.subject)
                    .await?;
            if condition.asks_approval() {
                approvals.push(ApprovalCondition {
                    condition_id: condition.id,
                    predicate,
                });
            } else {
                denials.push(predicate);
            }
        }
        let relaxed =
            GrantCompiler::grant_predicate(scope.clone(), domain.clone(), denials.clone());
        denials.extend(
            approvals
                .iter()
                .map(|condition| condition.predicate.clone()),
        );
        Ok(GrantPredicate {
            strict: GrantCompiler::grant_predicate(scope, domain, denials),
            relaxed,
            approvals,
        })
    }

    /// The predicate of one grant alone, for explanations.
    pub async fn grant_records(
        &self,
        environment: &mut Environment,
        model: &str,
        operation: &str,
        grant: &GrantRow,
    ) -> Result<SqlFragment, SecurityError> {
        Ok(self
            .compile_grant(environment, model, operation, grant, 0)
            .await?
            .strict)
    }

    async fn changed_records(
        &self,
        environment: &mut Environment,
        model: &str,
    ) -> Result<(), SecurityError> {
        if !Self::WATCHED_MODELS.contains(&model) {
            return Ok(());
        }
        if let Ok(mut changed) = self.changed.lock() {
            *changed = Some(HashMap::new());
        }
        if Self::VALIDATED_MODELS.contains(&model) {
            GrantValidator::validate(environment, &self.subject).await?;
        }
        Ok(())
    }
}

impl AccessPolicy for PermissionPolicy {
    fn user_id(&self) -> i64 {
        self.subject.user_id
    }

    fn rule<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        operation: &'a str,
    ) -> AccessFuture<'a, Arc<AccessRule>> {
        Box::pin(async move {
            self.rule_at(environment, model, operation, 0)
                .await
                .map_err(OrmError::from)
        })
    }

    fn field_access<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
    ) -> AccessFuture<'a, Arc<FieldAccess>> {
        Box::pin(async move {
            let permissions = self
                .model_permissions(environment, model)
                .await
                .map_err(OrmError::from)?;
            Ok(permissions.field_access.clone())
        })
    }

    fn records_changed<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
    ) -> AccessFuture<'a, ()> {
        Box::pin(async move {
            self.changed_records(environment, model)
                .await
                .map_err(OrmError::from)
        })
    }

    fn for_user<'a>(
        &'a self,
        environment: &'a mut Environment,
        user_id: i64,
    ) -> AccessFuture<'a, Arc<dyn AccessPolicy>> {
        Box::pin(async move {
            environment.enter_sudo();
            let user = UserContextLoader::load(environment, user_id).await;
            environment.leave_sudo();
            let policy = self
                .engine
                .policy(environment, &user.map_err(OrmError::from)?)
                .await
                .map_err(OrmError::from)?;
            let policy: Arc<dyn AccessPolicy> = policy;
            Ok(policy)
        })
    }
}
