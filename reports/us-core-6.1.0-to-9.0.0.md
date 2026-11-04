# fhir-diff: hl7.fhir.us.core@6.1.0 → hl7.fhir.us.core@9.0.0

| | Count |
|---|---:|
| Profiles compared | 71 |
| Added | 12 |
| Removed | 1 |
| Changed | 47 |
| Unchanged | 11 |
| Breaking changes | 74 |
| Warnings | 213 |
| Other changes | 85 |

## Breaking changes by profile

| Profile | Breaking | Warnings |
|---|---:|---:|
| [USCorePediatricHeadOccipitalFrontalCircumferencePercentileProfile](#uscorepediatricheadoccipitalfrontalcircumferencepercentileprofile) | 1 | 7 |
| [USCorePediatricBMIforAgeObservationProfile](#uscorepediatricbmiforageobservationprofile) | 1 | 7 |
| [USCorePediatricWeightForHeightObservationProfile](#uscorepediatricweightforheightobservationprofile) | 1 | 7 |
| [USCoreBloodPressureProfile](#uscorebloodpressureprofile) | 1 | 9 |
| [USCoreBMIProfile](#uscorebmiprofile) | 1 | 7 |
| [USCoreBodyHeightProfile](#uscorebodyheightprofile) | 1 | 7 |
| [USCoreBodyTemperatureProfile](#uscorebodytemperatureprofile) | 1 | 7 |
| [USCoreBodyWeightProfile](#uscorebodyweightprofile) | 1 | 7 |
| [USCoreCarePlanProfile](#uscorecareplanprofile) | 1 | 8 |
| [USCoreConditionProblemsHealthConcernsProfile](#uscoreconditionproblemshealthconcernsprofile) | 2 | 4 |
| [USCoreDiagnosticReportProfileLaboratoryReporting](#uscorediagnosticreportprofilelaboratoryreporting) | 4 | 4 |
| [USCoreDiagnosticReportProfileNoteExchange](#uscorediagnosticreportprofilenoteexchange) | 1 | 3 |
| [USCoreEncounterProfile](#uscoreencounterprofile) | 2 | 2 |
| [USCoreGoalProfile](#uscoregoalprofile) | 1 | 3 |
| [USCoreHeadCircumferenceProfile](#uscoreheadcircumferenceprofile) | 1 | 7 |
| [USCoreHeartRateProfile](#uscoreheartrateprofile) | 1 | 7 |
| [USCoreImmunizationProfile](#uscoreimmunizationprofile) | 5 | 6 |
| [USCoreImplantableDeviceProfile](#uscoreimplantabledeviceprofile) | 1 | 0 |
| [USCoreLocationProfile](#uscorelocationprofile) | 8 | 2 |
| [USCoreMedicationDispenseProfile](#uscoremedicationdispenseprofile) | 3 | 3 |
| [USCoreMedicationRequestProfile](#uscoremedicationrequestprofile) | 2 | 2 |
| [USCoreObservationClinicalResultProfile](#uscoreobservationclinicalresultprofile) | 2 | 8 |
| [USCoreLaboratoryResultObservationProfile](#uscorelaboratoryresultobservationprofile) | 7 | 9 |
| [USCoreObservationScreeningAssessmentProfile](#uscoreobservationscreeningassessmentprofile) | 1 | 2 |
| [USCoreProcedureProfile](#uscoreprocedureprofile) | 2 | 8 |
| [USCoreProvenance](#uscoreprovenance) | 1 | 6 |
| [USCorePulseOximetryProfile](#uscorepulseoximetryprofile) | 1 | 9 |
| [USCoreQuestionnaireResponseProfile](#uscorequestionnaireresponseprofile) | 10 | 1 |
| [USCoreRaceExtension](#uscoreraceextension) | 1 | 0 |
| [USCoreRespiratoryRateProfile](#uscorerespiratoryrateprofile) | 1 | 7 |
| [USCoreServiceRequestProfile](#uscoreservicerequestprofile) | 1 | 2 |
| [USCoreSmokingStatusProfile](#uscoresmokingstatusprofile) | 3 | 7 |
| [USCoreSpecimenProfile](#uscorespecimenprofile) | 3 | 1 |
| [USCoreVitalSignsProfile](#uscorevitalsignsprofile) | 1 | 7 |

## Profiles

### USCorePediatricHeadOccipitalFrontalCircumferencePercentileProfile

`http://hl7.org/fhir/us/core/StructureDefinition/head-occipital-frontal-circumference-percentile` (6.1.0 → 9.0.0) — Observation, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `value-set-changed` | `Observation.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-vital-signs → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113883.3.88.12.80.62 |
| warning | `value-set-changed` | `Observation.component.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-vital-signs → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113883.3.88.12.80.62 |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/CareTeam narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-careteam |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Organization narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-organization |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Patient narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Practitioner narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitioner |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/RelatedPerson narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-relatedperson |
| **breaking** | `must-support-added` | `Observation.performer` | Became mustSupport |

### USCorePediatricBMIforAgeObservationProfile

`http://hl7.org/fhir/us/core/StructureDefinition/pediatric-bmi-for-age` (6.1.0 → 9.0.0) — Observation, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `value-set-changed` | `Observation.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-vital-signs → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113883.3.88.12.80.62 |
| warning | `value-set-changed` | `Observation.component.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-vital-signs → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113883.3.88.12.80.62 |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/CareTeam narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-careteam |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Organization narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-organization |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Patient narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Practitioner narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitioner |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/RelatedPerson narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-relatedperson |
| **breaking** | `must-support-added` | `Observation.performer` | Became mustSupport |

### USCorePediatricWeightForHeightObservationProfile

`http://hl7.org/fhir/us/core/StructureDefinition/pediatric-weight-for-height` (6.1.0 → 9.0.0) — Observation, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `value-set-changed` | `Observation.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-vital-signs → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113883.3.88.12.80.62 |
| warning | `value-set-changed` | `Observation.component.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-vital-signs → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113883.3.88.12.80.62 |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/CareTeam narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-careteam |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Organization narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-organization |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Patient narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Practitioner narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitioner |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/RelatedPerson narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-relatedperson |
| **breaking** | `must-support-added` | `Observation.performer` | Became mustSupport |

### USCoreADIDocumentReferenceProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-adi-documentreference` — DocumentReference, Added

| Severity | Rule | Element | Change |
|---|---|---|---|
| info | `profile-added` | `DocumentReference` | The profile is new |

### USCoreAllergyIntolerance

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-allergyintolerance` (6.1.0 → 9.0.0) — AllergyIntolerance, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `value-set-changed` | `AllergyIntolerance.code` | Value set http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113762.1.4.1186.8 → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113762.1.4.1267.43 |
| warning | `target-narrowed` | `AllergyIntolerance.recorder` | Target http://hl7.org/fhir/StructureDefinition/Patient narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient |
| warning | `target-narrowed` | `AllergyIntolerance.recorder` | Target http://hl7.org/fhir/StructureDefinition/Practitioner narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitioner |
| warning | `target-narrowed` | `AllergyIntolerance.recorder` | Target http://hl7.org/fhir/StructureDefinition/RelatedPerson narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-relatedperson |

### USCoreAuthenticationTimeExtension

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-authentication-time` — Extension, Added

| Severity | Rule | Element | Change |
|---|---|---|---|
| info | `profile-added` | `Extension` | The profile is new |

### USCoreAverageBloodPressureProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-average-blood-pressure` — Observation, Added

| Severity | Rule | Element | Change |
|---|---|---|---|
| info | `profile-added` | `Observation` | The profile is new |

### USCoreBloodPressureProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-blood-pressure` (6.1.0 → 9.0.0) — Observation, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `value-set-changed` | `Observation.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-vital-signs → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113883.3.88.12.80.62 |
| warning | `value-set-changed` | `Observation.component.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-vital-signs → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113883.3.88.12.80.62 |
| warning | `value-set-changed` | `Observation.component:diastolic.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-vital-signs → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113883.3.88.12.80.62 |
| warning | `value-set-changed` | `Observation.component:systolic.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-vital-signs → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113883.3.88.12.80.62 |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/CareTeam narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-careteam |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Organization narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-organization |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Patient narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Practitioner narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitioner |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/RelatedPerson narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-relatedperson |
| **breaking** | `must-support-added` | `Observation.performer` | Became mustSupport |

### USCoreBMIProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-bmi` (6.1.0 → 9.0.0) — Observation, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `value-set-changed` | `Observation.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-vital-signs → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113883.3.88.12.80.62 |
| warning | `value-set-changed` | `Observation.component.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-vital-signs → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113883.3.88.12.80.62 |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/CareTeam narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-careteam |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Organization narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-organization |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Patient narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Practitioner narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitioner |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/RelatedPerson narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-relatedperson |
| **breaking** | `must-support-added` | `Observation.performer` | Became mustSupport |

### USCoreBodyHeightProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-body-height` (6.1.0 → 9.0.0) — Observation, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `value-set-changed` | `Observation.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-vital-signs → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113883.3.88.12.80.62 |
| warning | `value-set-changed` | `Observation.component.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-vital-signs → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113883.3.88.12.80.62 |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/CareTeam narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-careteam |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Organization narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-organization |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Patient narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Practitioner narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitioner |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/RelatedPerson narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-relatedperson |
| **breaking** | `must-support-added` | `Observation.performer` | Became mustSupport |

### USCoreBodyTemperatureProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-body-temperature` (6.1.0 → 9.0.0) — Observation, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `value-set-changed` | `Observation.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-vital-signs → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113883.3.88.12.80.62 |
| warning | `value-set-changed` | `Observation.component.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-vital-signs → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113883.3.88.12.80.62 |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/CareTeam narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-careteam |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Organization narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-organization |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Patient narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Practitioner narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitioner |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/RelatedPerson narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-relatedperson |
| **breaking** | `must-support-added` | `Observation.performer` | Became mustSupport |

### USCoreBodyWeightProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-body-weight` (6.1.0 → 9.0.0) — Observation, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `value-set-changed` | `Observation.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-vital-signs → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113883.3.88.12.80.62 |
| warning | `value-set-changed` | `Observation.component.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-vital-signs → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113883.3.88.12.80.62 |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/CareTeam narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-careteam |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Organization narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-organization |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Patient narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Practitioner narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitioner |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/RelatedPerson narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-relatedperson |
| **breaking** | `must-support-added` | `Observation.performer` | Became mustSupport |

### USCoreCareExperiencePreferenceProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-care-experience-preference` — Observation, Added

| Severity | Rule | Element | Change |
|---|---|---|---|
| info | `profile-added` | `Observation` | The profile is new |

### USCoreCarePlanProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-careplan` (6.1.0 → 9.0.0) — CarePlan, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `target-narrowed` | `CarePlan.addresses` | Target http://hl7.org/fhir/StructureDefinition/Condition narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-condition-problems-health-concerns |
| info | `min-decreased` | `CarePlan.category` | min 1 → 0 |
| **breaking** | `binding-stronger` | `CarePlan.category` | example → preferred |
| warning | `slice-removed` | `CarePlan.category:AssessPlan` | Slice AssessPlan was removed |
| warning | `target-narrowed` | `CarePlan.contributor` | Target http://hl7.org/fhir/StructureDefinition/CareTeam narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-careteam |
| warning | `target-narrowed` | `CarePlan.contributor` | Target http://hl7.org/fhir/StructureDefinition/Device narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-device |
| warning | `target-narrowed` | `CarePlan.contributor` | Target http://hl7.org/fhir/StructureDefinition/Organization narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-organization |
| warning | `target-narrowed` | `CarePlan.contributor` | Target http://hl7.org/fhir/StructureDefinition/Patient narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient |
| warning | `target-narrowed` | `CarePlan.contributor` | Target http://hl7.org/fhir/StructureDefinition/Practitioner narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitioner |
| warning | `target-narrowed` | `CarePlan.contributor` | Target http://hl7.org/fhir/StructureDefinition/RelatedPerson narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-relatedperson |
| info | `target-added` | `CarePlan.subject` | Target http://hl7.org/fhir/StructureDefinition/Group is allowed |

### USCoreCareTeam

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-careteam` (6.1.0 → 9.0.0) — CareTeam, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| info | `target-added` | `CareTeam.subject` | Target http://hl7.org/fhir/StructureDefinition/Group is allowed |

### USCoreConditionEncounterDiagnosisProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-condition-encounter-diagnosis` (6.1.0 → 9.0.0) — Condition, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| info | `must-support-removed` | `Condition.abatement` | No longer mustSupport |
| info | `must-support-removed` | `Condition.clinicalStatus` | No longer mustSupport |
| warning | `slice-removed` | `Condition.extension:assertedDate` | Slice assertedDate was removed |
| info | `must-support-removed` | `Condition.onset` | No longer mustSupport |
| warning | `target-narrowed` | `Condition.recorder` | Target http://hl7.org/fhir/StructureDefinition/Patient narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient |
| warning | `target-narrowed` | `Condition.recorder` | Target http://hl7.org/fhir/StructureDefinition/Practitioner narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitioner |
| warning | `target-narrowed` | `Condition.recorder` | Target http://hl7.org/fhir/StructureDefinition/RelatedPerson narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-relatedperson |
| info | `target-added` | `Condition.subject` | Target http://hl7.org/fhir/StructureDefinition/Group is allowed |
| info | `must-support-removed` | `Condition.verificationStatus` | No longer mustSupport |

### USCoreConditionProblemsHealthConcernsProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-condition-problems-health-concerns` (6.1.0 → 9.0.0) — Condition, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| info | `must-support-removed` | `Condition.category:screening-assessment` | No longer mustSupport |
| warning | `value-set-changed` | `Condition.category:screening-assessment` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-screening-assessment-condition-category → http://hl7.org/fhir/us/core/ValueSet/us-core-simple-observation-category |
| **breaking** | `must-support-added` | `Condition.meta` | Became mustSupport |
| **breaking** | `must-support-added` | `Condition.meta.lastUpdated` | Became mustSupport |
| warning | `target-narrowed` | `Condition.recorder` | Target http://hl7.org/fhir/StructureDefinition/Patient narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient |
| warning | `target-narrowed` | `Condition.recorder` | Target http://hl7.org/fhir/StructureDefinition/Practitioner narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitioner |
| warning | `target-narrowed` | `Condition.recorder` | Target http://hl7.org/fhir/StructureDefinition/RelatedPerson narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-relatedperson |
| info | `target-added` | `Condition.subject` | Target http://hl7.org/fhir/StructureDefinition/Group is allowed |

### USCoreCoverageProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-coverage` (6.1.0 → 9.0.0) — Coverage, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| info | `must-support-removed` | `Coverage.class:group.name` | No longer mustSupport |

### USCoreDeviceProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-device` — Device, Added

| Severity | Rule | Element | Change |
|---|---|---|---|
| info | `profile-added` | `Device` | The profile is new |

### USCoreDiagnosticReportProfileLaboratoryReporting

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-diagnosticreport-lab` (6.1.0 → 9.0.0) — DiagnosticReport, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `target-narrowed` | `DiagnosticReport.encounter` | Target http://hl7.org/fhir/StructureDefinition/Encounter narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-encounter |
| **breaking** | `must-support-added` | `DiagnosticReport.encounter` | Became mustSupport |
| **breaking** | `must-support-added` | `DiagnosticReport.meta` | Became mustSupport |
| **breaking** | `must-support-added` | `DiagnosticReport.meta.lastUpdated` | Became mustSupport |
| warning | `target-narrowed` | `DiagnosticReport.resultsInterpreter` | Target http://hl7.org/fhir/StructureDefinition/CareTeam narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-careteam |
| warning | `target-narrowed` | `DiagnosticReport.resultsInterpreter` | Target http://hl7.org/fhir/StructureDefinition/Organization narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-organization |
| warning | `target-narrowed` | `DiagnosticReport.resultsInterpreter` | Target http://hl7.org/fhir/StructureDefinition/Practitioner narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitioner |
| **breaking** | `must-support-added` | `DiagnosticReport.resultsInterpreter` | Became mustSupport |
| info | `target-added` | `DiagnosticReport.subject` | Target http://hl7.org/fhir/StructureDefinition/Group is allowed |
| info | `target-added` | `DiagnosticReport.subject` | Target http://hl7.org/fhir/us/core/StructureDefinition/us-core-device is allowed |
| info | `target-added` | `DiagnosticReport.subject` | Target http://hl7.org/fhir/us/core/StructureDefinition/us-core-location is allowed |

### USCoreDiagnosticReportProfileNoteExchange

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-diagnosticreport-note` (6.1.0 → 9.0.0) — DiagnosticReport, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| info | `must-support-removed` | `DiagnosticReport.media` | No longer mustSupport |
| info | `must-support-removed` | `DiagnosticReport.media.link` | No longer mustSupport |
| warning | `target-narrowed` | `DiagnosticReport.resultsInterpreter` | Target http://hl7.org/fhir/StructureDefinition/CareTeam narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-careteam |
| warning | `target-narrowed` | `DiagnosticReport.resultsInterpreter` | Target http://hl7.org/fhir/StructureDefinition/Organization narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-organization |
| warning | `target-narrowed` | `DiagnosticReport.resultsInterpreter` | Target http://hl7.org/fhir/StructureDefinition/Practitioner narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitioner |
| **breaking** | `must-support-added` | `DiagnosticReport.resultsInterpreter` | Became mustSupport |
| info | `target-added` | `DiagnosticReport.subject` | Target http://hl7.org/fhir/StructureDefinition/Group is allowed |
| info | `target-added` | `DiagnosticReport.subject` | Target http://hl7.org/fhir/us/core/StructureDefinition/us-core-device is allowed |
| info | `target-added` | `DiagnosticReport.subject` | Target http://hl7.org/fhir/us/core/StructureDefinition/us-core-location is allowed |

### USCoreDocumentReferenceProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-documentreference` (6.1.0 → 9.0.0) — DocumentReference, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `target-narrowed` | `DocumentReference.author` | Target http://hl7.org/fhir/StructureDefinition/Device narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-device |
| warning | `value-set-changed` | `DocumentReference.content.format` | Value set http://hl7.org/fhir/ValueSet/formatcodes → http://terminology.hl7.org/ValueSet/v3-HL7FormatCodes\|2.1.0 |
| info | `target-added` | `DocumentReference.subject` | Target http://hl7.org/fhir/StructureDefinition/Group is allowed |
| info | `target-added` | `DocumentReference.subject` | Target http://hl7.org/fhir/StructureDefinition/Practitioner is allowed |
| info | `target-added` | `DocumentReference.subject` | Target http://hl7.org/fhir/us/core/StructureDefinition/us-core-device is allowed |

### USCoreEncounterProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-encounter` (6.1.0 → 9.0.0) — Encounter, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| info | `slice-added` | `Encounter.extension:interpreterRequired` | Optional slice interpreterRequired was added |
| warning | `target-narrowed` | `Encounter.location.location` | Target http://hl7.org/fhir/StructureDefinition/Location narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-location |
| **breaking** | `must-support-added` | `Encounter.meta` | Became mustSupport |
| **breaking** | `must-support-added` | `Encounter.meta.lastUpdated` | Became mustSupport |
| info | `target-added` | `Encounter.subject` | Target http://hl7.org/fhir/StructureDefinition/Group is allowed |
| warning | `value-set-changed` | `Encounter.type` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-encounter-type → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113762.1.4.1267.23 |

### USCoreFamilyMemberHistoryProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-familymemberhistory` — FamilyMemberHistory, Added

| Severity | Rule | Element | Change |
|---|---|---|---|
| info | `profile-added` | `FamilyMemberHistory` | The profile is new |

### USCoreFamilyMemberHistoryRecorderExtension

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-familymemberhistory-recorder` — Extension, Added

| Severity | Rule | Element | Change |
|---|---|---|---|
| info | `profile-added` | `Extension` | The profile is new |

### USCoreGoalProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-goal` (6.1.0 → 9.0.0) — Goal, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| info | `binding-weaker` | `Goal.description` | extensible → preferred |
| warning | `target-narrowed` | `Goal.expressedBy` | Target http://hl7.org/fhir/StructureDefinition/Patient narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient |
| warning | `target-narrowed` | `Goal.expressedBy` | Target http://hl7.org/fhir/StructureDefinition/Practitioner narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitioner |
| warning | `target-narrowed` | `Goal.expressedBy` | Target http://hl7.org/fhir/StructureDefinition/RelatedPerson narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-relatedperson |
| **breaking** | `must-support-added` | `Goal.expressedBy` | Became mustSupport |
| info | `target-added` | `Goal.subject` | Target http://hl7.org/fhir/StructureDefinition/Group is allowed |
| info | `target-added` | `Goal.subject` | Target http://hl7.org/fhir/StructureDefinition/Organization is allowed |

### USCoreHeadCircumferenceProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-head-circumference` (6.1.0 → 9.0.0) — Observation, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `value-set-changed` | `Observation.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-vital-signs → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113883.3.88.12.80.62 |
| warning | `value-set-changed` | `Observation.component.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-vital-signs → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113883.3.88.12.80.62 |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/CareTeam narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-careteam |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Organization narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-organization |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Patient narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Practitioner narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitioner |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/RelatedPerson narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-relatedperson |
| **breaking** | `must-support-added` | `Observation.performer` | Became mustSupport |

### USCoreHeartRateProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-heart-rate` (6.1.0 → 9.0.0) — Observation, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `value-set-changed` | `Observation.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-vital-signs → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113883.3.88.12.80.62 |
| warning | `value-set-changed` | `Observation.component.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-vital-signs → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113883.3.88.12.80.62 |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/CareTeam narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-careteam |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Organization narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-organization |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Patient narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Practitioner narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitioner |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/RelatedPerson narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-relatedperson |
| **breaking** | `must-support-added` | `Observation.performer` | Became mustSupport |

### USCoreImmunizationProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-immunization` (6.1.0 → 9.0.0) — Immunization, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `invariant-changed` | `Immunization` | Invariant us-core-5 changed |
| warning | `target-narrowed` | `Immunization.encounter` | Target http://hl7.org/fhir/StructureDefinition/Encounter narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-encounter |
| **breaking** | `must-support-added` | `Immunization.encounter` | Became mustSupport |
| warning | `target-narrowed` | `Immunization.location` | Target http://hl7.org/fhir/StructureDefinition/Location narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-location |
| **breaking** | `must-support-added` | `Immunization.location` | Became mustSupport |
| **breaking** | `must-support-added` | `Immunization.lotNumber` | Became mustSupport |
| **breaking** | `must-support-added` | `Immunization.performer` | Became mustSupport |
| warning | `target-narrowed` | `Immunization.performer.actor` | Target http://hl7.org/fhir/StructureDefinition/Organization narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-organization |
| warning | `target-narrowed` | `Immunization.performer.actor` | Target http://hl7.org/fhir/StructureDefinition/Practitioner narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitioner |
| warning | `target-narrowed` | `Immunization.performer.actor` | Target http://hl7.org/fhir/StructureDefinition/PractitionerRole narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitionerrole |
| **breaking** | `must-support-added` | `Immunization.performer.actor` | Became mustSupport |

### USCoreImplantableDeviceProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-implantable-device` — Device, Removed

| Severity | Rule | Element | Change |
|---|---|---|---|
| **breaking** | `profile-removed` | `Device` | The profile is not in the new package |

### USCoreIndividualSexExtension

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-individual-sex` — Extension, Added

| Severity | Rule | Element | Change |
|---|---|---|---|
| info | `profile-added` | `Extension` | The profile is new |

### USCoreInterpreterNeededExtension

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-interpreter-needed` — Extension, Added

| Severity | Rule | Element | Change |
|---|---|---|---|
| info | `profile-added` | `Extension` | The profile is new |

### USCoreLocationProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-location` (6.1.0 → 9.0.0) — Location, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `value-set-changed` | `Location.address.state` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-usps-state → http://terminology.hl7.org/ValueSet/USPS-State |
| **breaking** | `must-support-added` | `Location.identifier` | Became mustSupport |
| **breaking** | `must-support-added` | `Location.type` | Became mustSupport |
| warning | `value-set-changed` | `Location.type` | Value set http://terminology.hl7.org/ValueSet/v3-ServiceDeliveryLocationRoleType → http://hl7.org/fhir/us/core/ValueSet/us-core-location-type |
| **breaking** | `min-increased` | `Location.type.coding` | min 0 → 1 |
| **breaking** | `must-support-added` | `Location.type.coding` | Became mustSupport |
| **breaking** | `min-increased` | `Location.type.coding.code` | min 0 → 1 |
| **breaking** | `must-support-added` | `Location.type.coding.code` | Became mustSupport |
| **breaking** | `min-increased` | `Location.type.coding.system` | min 0 → 1 |
| **breaking** | `must-support-added` | `Location.type.coding.system` | Became mustSupport |

### USCoreMedicationAdherenceExtension

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-medication-adherence` — Extension, Added

| Severity | Rule | Element | Change |
|---|---|---|---|
| info | `profile-added` | `Extension` | The profile is new |

### USCoreMedicationDispenseProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-medicationdispense` (6.1.0 → 9.0.0) — MedicationDispense, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `target-narrowed` | `MedicationDispense.context` | Target http://hl7.org/fhir/StructureDefinition/Encounter narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-encounter |
| **breaking** | `must-support-added` | `MedicationDispense.context` | Became mustSupport |
| **breaking** | `must-support-added` | `MedicationDispense.dosageInstruction.route` | Became mustSupport |
| **breaking** | `binding-stronger` | `MedicationDispense.dosageInstruction.route` | example → extensible |
| warning | `value-set-changed` | `MedicationDispense.dosageInstruction.route` | Value set http://hl7.org/fhir/ValueSet/route-codes → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113762.1.4.1267.22 |
| warning | `target-narrowed` | `MedicationDispense.performer.actor` | Target http://hl7.org/fhir/StructureDefinition/Device narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-device |
| info | `target-added` | `MedicationDispense.subject` | Target http://hl7.org/fhir/StructureDefinition/Group is allowed |

### USCoreMedicationRequestProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-medicationrequest` (6.1.0 → 9.0.0) — MedicationRequest, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| **breaking** | `must-support-added` | `MedicationRequest.dosageInstruction.route` | Became mustSupport |
| **breaking** | `binding-stronger` | `MedicationRequest.dosageInstruction.route` | example → extensible |
| warning | `value-set-changed` | `MedicationRequest.dosageInstruction.route` | Value set http://hl7.org/fhir/ValueSet/route-codes → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113762.1.4.1267.22 |
| info | `slice-added` | `MedicationRequest.extension:medicationAdherence` | Optional slice medicationAdherence was added |
| warning | `target-narrowed` | `MedicationRequest.requester` | Target http://hl7.org/fhir/StructureDefinition/Device narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-device |
| info | `target-added` | `MedicationRequest.subject` | Target http://hl7.org/fhir/StructureDefinition/Group is allowed |

### USCoreObservationADIDocumentationProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-observation-adi-documentation` — Observation, Added

| Severity | Rule | Element | Change |
|---|---|---|---|
| info | `profile-added` | `Observation` | The profile is new |

### USCoreObservationClinicalResultProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-observation-clinical-result` (6.1.0 → 9.0.0) — Observation, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `invariant-changed` | `Observation.effective` | Invariant us-core-1 changed |
| warning | `target-narrowed` | `Observation.encounter` | Target http://hl7.org/fhir/StructureDefinition/Encounter narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-encounter |
| **breaking** | `must-support-added` | `Observation.encounter` | Became mustSupport |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/CareTeam narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-careteam |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Organization narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-organization |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Patient narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Practitioner narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitioner |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/RelatedPerson narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-relatedperson |
| **breaking** | `must-support-added` | `Observation.performer` | Became mustSupport |
| info | `target-added` | `Observation.subject` | Target http://hl7.org/fhir/StructureDefinition/Group is allowed |
| info | `target-added` | `Observation.subject` | Target http://hl7.org/fhir/us/core/StructureDefinition/us-core-device is allowed |
| info | `target-added` | `Observation.subject` | Target http://hl7.org/fhir/us/core/StructureDefinition/us-core-location is allowed |
| warning | `invariant-changed` | `Observation.value` | Invariant us-core-3 changed |

### USCoreLaboratoryResultObservationProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-observation-lab` (6.1.0 → 9.0.0) — Observation, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `invariant-changed` | `Observation.effective` | Invariant us-core-1 changed |
| warning | `target-narrowed` | `Observation.encounter` | Target http://hl7.org/fhir/StructureDefinition/Encounter narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-encounter |
| **breaking** | `must-support-added` | `Observation.encounter` | Became mustSupport |
| **breaking** | `must-support-added` | `Observation.interpretation` | Became mustSupport |
| **breaking** | `must-support-added` | `Observation.meta` | Became mustSupport |
| **breaking** | `must-support-added` | `Observation.meta.lastUpdated` | Became mustSupport |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/CareTeam narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-careteam |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Organization narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-organization |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Patient narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Practitioner narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitioner |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/RelatedPerson narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-relatedperson |
| **breaking** | `must-support-added` | `Observation.performer` | Became mustSupport |
| **breaking** | `must-support-added` | `Observation.referenceRange` | Became mustSupport |
| **breaking** | `invariant-added` | `Observation.referenceRange` | Invariant us-core-22: The system SHALL be UCUM for coded quantity units. |
| info | `target-added` | `Observation.subject` | Target http://hl7.org/fhir/StructureDefinition/Group is allowed |
| info | `target-added` | `Observation.subject` | Target http://hl7.org/fhir/us/core/StructureDefinition/us-core-device is allowed |
| info | `target-added` | `Observation.subject` | Target http://hl7.org/fhir/us/core/StructureDefinition/us-core-location is allowed |
| warning | `invariant-changed` | `Observation.value` | Invariant us-core-3 changed |
| warning | `invariant-changed` | `Observation.value` | Invariant us-core-4 changed |

### USCoreObservationOccupationProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-observation-occupation` (6.1.0 → 9.0.0) — Observation, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/CareTeam narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-careteam |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Organization narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-organization |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Patient narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Practitioner narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitioner |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/RelatedPerson narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-relatedperson |

### USCoreObservationPregnancyIntentProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-observation-pregnancyintent` (6.1.0 → 9.0.0) — Observation, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/CareTeam narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-careteam |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Organization narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-organization |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Patient narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Practitioner narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitioner |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/RelatedPerson narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-relatedperson |
| warning | `value-set-changed` | `Observation.valueCodeableConcept` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-pregnancy-intent → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113762.1.4.1166.22 |

### USCoreObservationPregnancyStatusProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-observation-pregnancystatus` (6.1.0 → 9.0.0) — Observation, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/CareTeam narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-careteam |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Organization narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-organization |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Patient narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Practitioner narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitioner |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/RelatedPerson narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-relatedperson |

### USCoreObservationScreeningAssessmentProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-observation-screening-assessment` (6.1.0 → 9.0.0) — Observation, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| info | `invariant-removed` | `Observation` | Invariant us-core-3 was removed |
| info | `must-support-removed` | `Observation.category:screening-assessment` | No longer mustSupport |
| warning | `value-set-changed` | `Observation.category:screening-assessment` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-screening-assessment-observation-category → http://hl7.org/fhir/us/core/ValueSet/us-core-screening-assessment-observation-maximum-category |
| warning | `invariant-changed` | `Observation.effective` | Invariant us-core-1 changed |
| info | `target-added` | `Observation.subject` | Target http://hl7.org/fhir/StructureDefinition/Group is allowed |
| info | `target-added` | `Observation.subject` | Target http://hl7.org/fhir/us/core/StructureDefinition/us-core-device is allowed |
| info | `target-added` | `Observation.subject` | Target http://hl7.org/fhir/us/core/StructureDefinition/us-core-location is allowed |
| **breaking** | `invariant-added` | `Observation.value` | Invariant us-core-3: The system SHALL be UCUM for coded quantity units. |

### USCoreObservationSexualOrientationProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-observation-sexual-orientation` (6.1.0 → 9.0.0) — Observation, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `value-set-changed` | `Observation.valueCodeableConcept` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-sexual-orientation → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113762.1.4.1240.11 |

### USCoreOrganizationProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-organization` (6.1.0 → 9.0.0) — Organization, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `value-set-changed` | `Organization.address.state` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-usps-state → http://terminology.hl7.org/ValueSet/USPS-State |

### USCorePatientProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient` (6.1.0 → 9.0.0) — Patient, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `value-set-changed` | `Patient.address.state` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-usps-state → http://terminology.hl7.org/ValueSet/USPS-State |
| warning | `value-set-changed` | `Patient.communication.language` | Value set http://hl7.org/fhir/us/core/ValueSet/simple-language → http://terminology.hl7.org/ValueSet/Languages |
| warning | `slice-removed` | `Patient.extension:birthsex` | Slice birthsex was removed |
| warning | `slice-removed` | `Patient.extension:genderIdentity` | Slice genderIdentity was removed |
| info | `slice-added` | `Patient.extension:interpreterRequired` | Optional slice interpreterRequired was added |
| info | `min-decreased` | `Patient.gender` | min 1 → 0 |
| info | `must-support-removed` | `Patient.gender` | No longer mustSupport |

### USCorePractitionerProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitioner` (6.1.0 → 9.0.0) — Practitioner, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `value-set-changed` | `Practitioner.address.state` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-usps-state → http://terminology.hl7.org/ValueSet/USPS-State |
| info | `slice-added` | `Practitioner.identifier:NCSBNID` | Optional slice NCSBNID was added |

### USCorePractitionerRoleProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitionerrole` (6.1.0 → 9.0.0) — PractitionerRole, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `invariant-changed` | `PractitionerRole` | Invariant pd-1 changed |
| warning | `invariant-changed` | `PractitionerRole` | Invariant us-core-13 changed |
| warning | `target-narrowed` | `PractitionerRole.location` | Target http://hl7.org/fhir/StructureDefinition/Location narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-location |
| warning | `value-set-changed` | `PractitionerRole.specialty` | Value set http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.114222.4.11.1066 → http://hl7.org/fhir/us/core/ValueSet/us-core-practitionerrole-specialty |

### USCoreProcedureProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-procedure` (6.1.0 → 9.0.0) — Procedure, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `target-narrowed` | `Procedure.encounter` | Target http://hl7.org/fhir/StructureDefinition/Encounter narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-encounter |
| **breaking** | `must-support-added` | `Procedure.encounter` | Became mustSupport |
| warning | `target-narrowed` | `Procedure.performer.actor` | Target http://hl7.org/fhir/StructureDefinition/Device narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-device |
| warning | `target-narrowed` | `Procedure.performer.actor` | Target http://hl7.org/fhir/StructureDefinition/Organization narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-organization |
| warning | `target-narrowed` | `Procedure.performer.actor` | Target http://hl7.org/fhir/StructureDefinition/Patient narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient |
| warning | `target-narrowed` | `Procedure.performer.actor` | Target http://hl7.org/fhir/StructureDefinition/Practitioner narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitioner |
| warning | `target-narrowed` | `Procedure.performer.actor` | Target http://hl7.org/fhir/StructureDefinition/PractitionerRole narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitionerrole |
| warning | `target-narrowed` | `Procedure.performer.actor` | Target http://hl7.org/fhir/StructureDefinition/RelatedPerson narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-relatedperson |
| **breaking** | `binding-stronger` | `Procedure.reasonCode` | example → extensible |
| warning | `value-set-changed` | `Procedure.reasonCode` | Value set http://hl7.org/fhir/ValueSet/procedure-reason → http://hl7.org/fhir/us/core/ValueSet/us-core-condition-code |
| info | `target-added` | `Procedure.subject` | Target http://hl7.org/fhir/StructureDefinition/Group is allowed |

### USCoreProvenance

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-provenance` (6.1.0 → 9.0.0) — Provenance, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `value-set-changed` | `Provenance.agent.type` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-provenance-participant-type → http://terminology.hl7.org/ValueSet/provenance-agent-type |
| warning | `target-narrowed` | `Provenance.agent.who` | Target http://hl7.org/fhir/StructureDefinition/Device narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-device |
| warning | `value-set-changed` | `Provenance.agent:ProvenanceAuthor.type` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-provenance-participant-type → http://terminology.hl7.org/ValueSet/provenance-agent-type |
| warning | `target-narrowed` | `Provenance.agent:ProvenanceAuthor.who` | Target http://hl7.org/fhir/StructureDefinition/Device narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-device |
| warning | `value-set-changed` | `Provenance.agent:ProvenanceTransmitter.type` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-provenance-participant-type → http://terminology.hl7.org/ValueSet/provenance-agent-type |
| **breaking** | `fixed-changed` | `Provenance.agent:ProvenanceTransmitter.type` | Fixed/pattern value changed |
| warning | `target-narrowed` | `Provenance.agent:ProvenanceTransmitter.who` | Target http://hl7.org/fhir/StructureDefinition/Device narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-device |

### USCorePulseOximetryProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-pulse-oximetry` (6.1.0 → 9.0.0) — Observation, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `value-set-changed` | `Observation.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-vital-signs → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113883.3.88.12.80.62 |
| warning | `value-set-changed` | `Observation.component.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-vital-signs → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113883.3.88.12.80.62 |
| warning | `value-set-changed` | `Observation.component:Concentration.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-vital-signs → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113883.3.88.12.80.62 |
| warning | `value-set-changed` | `Observation.component:FlowRate.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-vital-signs → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113883.3.88.12.80.62 |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/CareTeam narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-careteam |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Organization narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-organization |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Patient narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Practitioner narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitioner |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/RelatedPerson narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-relatedperson |
| **breaking** | `must-support-added` | `Observation.performer` | Became mustSupport |

### USCoreQuestionnaireResponseProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-questionnaireresponse` (6.1.0 → 9.0.0) — QuestionnaireResponse, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| **breaking** | `invariant-added` | `QuestionnaireResponse` | Invariant sdcqr-3: Can either have source or source extension, but not both |
| warning | `target-narrowed` | `QuestionnaireResponse.author` | Target http://hl7.org/fhir/StructureDefinition/Device narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-device |
| **breaking** | `min-increased` | `QuestionnaireResponse.authored` | min 0 → 1 |
| info | `slice-added` | `QuestionnaireResponse.extension:adheresTo` | Optional slice adheresTo was added |
| info | `slice-added` | `QuestionnaireResponse.extension:completionMode` | Optional slice completionMode was added |
| info | `slice-added` | `QuestionnaireResponse.extension:signature` | Optional slice signature was added |
| info | `slice-added` | `QuestionnaireResponse.extension:triggeredBy` | Optional slice triggeredBy was added |
| **breaking** | `must-support-added` | `QuestionnaireResponse.identifier` | Became mustSupport |
| **breaking** | `invariant-added` | `QuestionnaireResponse.item` | Invariant qrs-2: Repeated answers are combined in the answers array of a single item |
| **breaking** | `must-support-added` | `QuestionnaireResponse.item.answer` | Became mustSupport |
| info | `slice-added` | `QuestionnaireResponse.item.answer.extension:itemAnswerMedia` | Optional slice itemAnswerMedia was added |
| info | `slice-added` | `QuestionnaireResponse.item.answer.extension:itemWeight` | Optional slice itemWeight was added |
| **breaking** | `must-support-added` | `QuestionnaireResponse.item.answer.item` | Became mustSupport |
| info | `slice-added` | `QuestionnaireResponse.item.extension:ItemSignature` | Optional slice ItemSignature was added |
| info | `slice-added` | `QuestionnaireResponse.item.extension:itemMedia` | Optional slice itemMedia was added |
| **breaking** | `must-support-added` | `QuestionnaireResponse.item.item` | Became mustSupport |
| **breaking** | `must-support-added` | `QuestionnaireResponse.item.text` | Became mustSupport |
| **breaking** | `min-increased` | `QuestionnaireResponse.questionnaire` | min 0 → 1 |
| info | `slice-added` | `QuestionnaireResponse.questionnaire.extension:questionnaireDisplay` | Optional slice questionnaireDisplay was added |
| **breaking** | `must-support-added` | `QuestionnaireResponse.questionnaire.extension:questionnaireDisplay` | New slice questionnaireDisplay is mustSupport |
| info | `slice-added` | `QuestionnaireResponse.source.extension:r5Source` | Optional slice r5Source was added |
| info | `target-added` | `QuestionnaireResponse.subject` | Target http://hl7.org/fhir/StructureDefinition/Resource is allowed |

### USCoreRaceExtension

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-race` (6.1.0 → 9.0.0) — Extension, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| **breaking** | `invariant-added` | `Extension` | Invariant us-core-23: If "ASKU" or "UNK" are present, then no other OMB race categories can be present. |
| info | `max-increased` | `Extension.extension:ombCategory` | max 5 → 6 |

### USCoreRespiratoryRateProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-respiratory-rate` (6.1.0 → 9.0.0) — Observation, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `value-set-changed` | `Observation.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-vital-signs → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113883.3.88.12.80.62 |
| warning | `value-set-changed` | `Observation.component.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-vital-signs → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113883.3.88.12.80.62 |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/CareTeam narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-careteam |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Organization narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-organization |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Patient narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Practitioner narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitioner |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/RelatedPerson narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-relatedperson |
| **breaking** | `must-support-added` | `Observation.performer` | Became mustSupport |

### USCoreServiceRequestProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-servicerequest` (6.1.0 → 9.0.0) — ServiceRequest, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `target-narrowed` | `ServiceRequest.encounter` | Target http://hl7.org/fhir/StructureDefinition/Encounter narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-encounter |
| **breaking** | `must-support-added` | `ServiceRequest.encounter` | Became mustSupport |
| warning | `target-narrowed` | `ServiceRequest.requester` | Target http://hl7.org/fhir/StructureDefinition/Device narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-device |
| info | `target-added` | `ServiceRequest.subject` | Target http://hl7.org/fhir/StructureDefinition/Group is allowed |
| info | `target-added` | `ServiceRequest.subject` | Target http://hl7.org/fhir/us/core/StructureDefinition/us-core-device is allowed |
| info | `target-added` | `ServiceRequest.subject` | Target http://hl7.org/fhir/us/core/StructureDefinition/us-core-location is allowed |

### USCoreSimpleObservationProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-simple-observation` (6.1.0 → 9.0.0) — Observation, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| info | `must-support-removed` | `Observation.category:us-core` | No longer mustSupport |
| info | `target-added` | `Observation.subject` | Target http://hl7.org/fhir/StructureDefinition/Group is allowed |
| info | `target-added` | `Observation.subject` | Target http://hl7.org/fhir/us/core/StructureDefinition/us-core-device is allowed |
| info | `target-added` | `Observation.subject` | Target http://hl7.org/fhir/us/core/StructureDefinition/us-core-location is allowed |

### USCoreSmokingStatusProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-smokingstatus` (6.1.0 → 9.0.0) — Observation, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| **breaking** | `invariant-added` | `Observation` | Invariant us-core-24: Observation.code 72166-2\|Tobacco smoking status or 11367-0\|History of Tobacco use SHALL use valueCodeableConcept |
| warning | `invariant-warning-added` | `Observation` | Invariant us-core-25: For Observation.code 401201003\|Cigarette pack-years or 782516008\|Number of calculated smoking pack years SHOULD use valueQuantity |
| warning | `value-set-changed` | `Observation.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-smoking-status-observation-codes → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113762.1.4.1267.6 |
| info | `type-added` | `Observation.effective` | Type effectivePeriod is allowed |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/CareTeam narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-careteam |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Organization narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-organization |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Patient narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Practitioner narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitioner |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/RelatedPerson narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-relatedperson |
| **breaking** | `must-support-added` | `Observation.performer` | Became mustSupport |
| info | `must-support-removed` | `Observation.value` | No longer mustSupport |
| info | `invariant-removed` | `Observation.value` | Invariant us-core-3 was removed |
| info | `slice-added` | `Observation.value:valueCodeableConcept` | Optional slice valueCodeableConcept was added |
| **breaking** | `must-support-added` | `Observation.value:valueCodeableConcept` | New slice valueCodeableConcept is mustSupport |

### USCoreSpecimenProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-specimen` (6.1.0 → 9.0.0) — Specimen, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| **breaking** | `must-support-added` | `Specimen.accessionIdentifier` | Became mustSupport |
| **breaking** | `binding-stronger` | `Specimen.collection.bodySite` | example → extensible |
| warning | `value-set-changed` | `Specimen.condition` | Value set http://terminology.hl7.org/ValueSet/v2-0493 → http://hl7.org/fhir/us/core/ValueSet/us-core-specimen-condition |
| **breaking** | `must-support-added` | `Specimen.identifier` | Became mustSupport |
| info | `target-added` | `Specimen.subject` | Target http://hl7.org/fhir/StructureDefinition/Group is allowed |
| info | `target-added` | `Specimen.subject` | Target http://hl7.org/fhir/StructureDefinition/Substance is allowed |
| info | `target-added` | `Specimen.subject` | Target http://hl7.org/fhir/us/core/StructureDefinition/us-core-device is allowed |
| info | `target-added` | `Specimen.subject` | Target http://hl7.org/fhir/us/core/StructureDefinition/us-core-location is allowed |

### USCoreTreatmentInterventionPreferenceProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-treatment-intervention-preference` — Observation, Added

| Severity | Rule | Element | Change |
|---|---|---|---|
| info | `profile-added` | `Observation` | The profile is new |

### USCoreVitalSignsProfile

`http://hl7.org/fhir/us/core/StructureDefinition/us-core-vital-signs` (6.1.0 → 9.0.0) — Observation, Changed

| Severity | Rule | Element | Change |
|---|---|---|---|
| warning | `value-set-changed` | `Observation.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-vital-signs → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113883.3.88.12.80.62 |
| warning | `value-set-changed` | `Observation.component.code` | Value set http://hl7.org/fhir/us/core/ValueSet/us-core-vital-signs → http://cts.nlm.nih.gov/fhir/ValueSet/2.16.840.1.113883.3.88.12.80.62 |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/CareTeam narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-careteam |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Organization narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-organization |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Patient narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/Practitioner narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitioner |
| warning | `target-narrowed` | `Observation.performer` | Target http://hl7.org/fhir/StructureDefinition/RelatedPerson narrowed to http://hl7.org/fhir/us/core/StructureDefinition/us-core-relatedperson |
| **breaking** | `must-support-added` | `Observation.performer` | Became mustSupport |

## Not compared

- hl7.fhir.us.core@6.1.0: base http://hl7.org/fhir/uv/sdc/StructureDefinition/sdc-questionnaireresponse is in no loaded package; compared over the core type
