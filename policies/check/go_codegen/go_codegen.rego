package after_resolution

import rego.v1

renderable_types := {
	"string",
	"string[]",
	"int",
	"int[]",
	"double",
	"double[]",
	"boolean",
	"boolean[]",
}

renderable_value_types := {
	"int",
	"double",
}

# Enums arrive as an object with members, which the template renders; every
# other type arrives as a string.
deny contains finding if {
	some attr in input.registry.attributes
	is_string(attr.type)
	not attr.type in renderable_types

	finding := {
		"id": "go_codegen_unsupported_attribute_type",
		"context": {
			"attribute_key": attr.key,
			"attribute_type": attr.type,
		},
		"message": sprintf(
			"Attribute '%s' has type '%s', which the Go template does not render. Use one of: %s, or an enum.",
			[attr.key, attr.type, concat(", ", sort(renderable_types))],
		),
		"level": "violation",
	}
}

# An enum becomes one Go type, so its members must share a value type. Ints
# and doubles share one, since an int literal fits a float64 field.
deny contains finding if {
	some attr in input.registry.attributes
	is_object(attr.type)
	kinds := {enum_member_kind(member.value) | some member in attr.type.members}
	count(kinds) > 1

	finding := {
		"id": "go_codegen_mixed_enum_members",
		"context": {
			"attribute_key": attr.key,
			"member_kinds": sort(kinds),
		},
		"message": sprintf(
			"Attribute '%s' has enum members of more than one value type (%s). The Go template gives an enum one Go type, so its members must be all strings, all numbers, or all booleans.",
			[attr.key, concat(", ", sort(kinds))],
		),
		"level": "violation",
	}
}

enum_member_kind(value) := "string" if is_string(value)

enum_member_kind(value) := "number" if is_number(value)

enum_member_kind(value) := "boolean" if is_boolean(value)

deny contains finding if {
	some attr in input.registry.attributes
	count(split(attr.key, ".")) < 2

	finding := {
		"id": "go_codegen_attribute_without_namespace",
		"context": {"attribute_key": attr.key},
		"message": sprintf(
			"Attribute '%s' has no namespace. The Go template puts each attribute in a package named for its namespace and names it after the rest of the key, so the key needs both.",
			[attr.key],
		),
		"level": "violation",
	}
}

deny contains finding if {
	some metric in input.registry.metrics
	count(split(metric.name, ".")) < 2

	finding := {
		"id": "go_codegen_metric_without_namespace",
		"context": {},
		"message": sprintf(
			"Metric '%s' has no namespace. The Go template puts each metric in a package named for its namespace and names it after the rest of the name, so the name needs both.",
			[metric.name],
		),
		"level": "violation",
		"signal_type": "metric",
		"signal_name": metric.name,
	}
}

deny contains finding if {
	some span in input.registry.spans
	count(split(span.type, ".")) < 2

	finding := {
		"id": "go_codegen_span_without_namespace",
		"context": {},
		"message": sprintf(
			"Span '%s' has no namespace. The Go template puts each span in a package named for its namespace and names it after the rest of the type, so the type needs both.",
			[span.type],
		),
		"level": "violation",
		"signal_type": "span",
		"signal_name": span.type,
	}
}

# A span with more than one name template gets one starter per template, so
# each template needs an ID. The generator takes the IDs from
# annotations.code_generation.name_templates, or derives them from the
# template placeholders. The checks below cover the parts that do not depend
# on template params. A collision that only appears after vendor_prefixes is
# applied stays in the generator.
span_name_template_id_pattern := "^[a-z][a-z0-9]*(_[a-z0-9]+)*$"

span_definitions contains span if {
	some span in input.registry.spans
}

# The resolved registry mirrors every span into refinements.spans with
# id == type. The generator only renders refinements whose id differs from
# the type of the span they refine.
span_definitions contains span if {
	some span in object.get(input, ["refinements", "spans"], [])
	span.id != span.type
}

span_signal_name(span) := object.get(span, "id", span.type)

span_name_templates(span) := templates if {
	templates := object.get(span, ["name", "templates"], [])
	is_array(templates)
} else := []

span_name_template_map(span) := ids if {
	annotations := object.get(span, "annotations", null)
	is_object(annotations)
	code_generation := object.get(annotations, "code_generation", null)
	is_object(code_generation)
	ids := object.get(code_generation, "name_templates", null)
} else := null

template_attributes(template) := attributes if {
	is_object(template)
	attributes := object.get(template, "attributes", [])
	is_array(attributes)
} else := []

template_pattern(template) := pattern if {
	is_object(template)
	pattern := object.get(template, "pattern", "")
	is_string(pattern)
} else := ""

format_name_template_patterns(patterns) := concat(" and ", [sprintf("`%s`", [pattern]) |
	some pattern in patterns
])

# The generator rejects the annotation on a span with at most one template,
# before it looks at the map's contents.
deny contains finding if {
	some span in span_definitions
	templates := span_name_templates(span)
	count(templates) <= 1
	ids := span_name_template_map(span)
	ids != null
	span_name := span_signal_name(span)

	finding := {
		"id": "go_codegen_span_name_template_map_on_single_template",
		"context": {"template_count": count(templates)},
		"message": sprintf(
			"Span '%s' sets annotations.code_generation.name_templates, which is only for a span with more than one name template.",
			[span_name],
		),
		"level": "violation",
		"signal_type": "span",
		"signal_name": span_name,
	}
}

# With an explicit map, the generator reports the first of these problems in
# this order: a value that is not a map, an ID that is not lower snake case,
# an ID whose pattern is not one of the templates, two IDs on one pattern,
# and a template with no ID.
deny contains finding if {
	some span in span_definitions
	templates := span_name_templates(span)
	count(templates) > 1
	ids := span_name_template_map(span)
	ids != null
	span_name := span_signal_name(span)
	problem := span_name_template_map_problem(span_name, templates, ids)

	finding := {
		"id": problem.id,
		"context": problem.context,
		"message": problem.message,
		"level": "violation",
		"signal_type": "span",
		"signal_name": span_name,
	}
}

span_name_template_map_problem(span_name, templates, ids) := problem if {
	not is_object(ids)
	problem := {
		"id": "go_codegen_invalid_span_name_template_map",
		"context": {"name_templates": ids},
		"message": sprintf(
			"Span '%s' has annotations.code_generation.name_templates that is not a map from an ID to a template pattern.",
			[span_name],
		),
	}
} else := problem if {
	invalid := invalid_span_name_template_ids(ids)
	count(invalid) > 0
	problem := {
		"id": "go_codegen_invalid_span_name_template_id",
		"context": {"template_ids": invalid},
		"message": sprintf(
			"Span '%s' has name template IDs that are not lower snake case: %s.",
			[span_name, concat(", ", invalid)],
		),
	}
} else := problem if {
	unknown := unknown_span_name_template_ids(templates, ids)
	count(unknown) > 0
	problem := {
		"id": "go_codegen_unknown_span_name_template_pattern",
		"context": {"template_ids": unknown},
		"message": sprintf(
			"Span '%s' has name template IDs whose pattern matches none of its templates: %s.",
			[span_name, concat(", ", unknown)],
		),
	}
} else := problem if {
	shared := shared_span_name_template_ids(ids)
	count(shared) > 0
	problem := {
		"id": "go_codegen_shared_span_name_template_pattern",
		"context": {"template_ids": shared},
		"message": sprintf(
			"Span '%s' has name template IDs that point at the same template: %s.",
			[span_name, concat("; ", shared)],
		),
	}
} else := problem if {
	unnamed := unnamed_span_name_template_patterns(templates, ids)
	count(unnamed) > 0
	problem := {
		"id": "go_codegen_unnamed_span_name_template",
		"context": {"patterns": unnamed},
		"message": sprintf(
			"Span '%s' has name templates without an ID: %s.",
			[span_name, concat(", ", [sprintf("`%s`", [pattern]) | some pattern in unnamed])],
		),
	}
}

invalid_span_name_template_ids(ids) := sort([id |
	some id in object.keys(ids)
	not regex.match(span_name_template_id_pattern, id)
])

unknown_span_name_template_ids(templates, ids) := sort([id |
	some id, pattern in ids
	not span_name_template_pattern_exists(pattern, templates)
])

span_name_template_pattern_exists(pattern, templates) if {
	some template in templates
	template_pattern(template) == pattern
}

shared_span_name_template_ids(ids) := shared if {
	patterns := {pattern | some _, pattern in ids}
	sorted_patterns := sort([pattern | some pattern in patterns])
	shared := [joined |
		some pattern in sorted_patterns
		ids_for_pattern := sort([id | some id, value in ids; value == pattern])
		count(ids_for_pattern) > 1
		joined := concat(" and ", ids_for_pattern)
	]
}

unnamed_span_name_template_patterns(templates, ids) := [pattern |
	some template in templates
	pattern := template_pattern(template)
	not span_name_template_pattern_assigned(pattern, ids)
]

span_name_template_pattern_assigned(pattern, ids) if {
	some _, assigned in ids
	assigned == pattern
}

# Without an explicit map, an ID is derived from the template's placeholder
# attributes. The derived ID also depends on vendor_prefixes, but two
# templates with the same placeholder sequence derive the same ID for every
# parameter value, so that collision is reported here.
deny contains finding if {
	some span in span_definitions
	templates := span_name_templates(span)
	count(templates) > 1
	ids := span_name_template_map(span)
	ids == null
	some collision in guaranteed_span_name_template_id_collisions(templates)
	span_name := span_signal_name(span)

	finding := {
		"id": "go_codegen_span_name_template_id_collision",
		"context": {"derived_id": collision.id, "patterns": collision.patterns},
		"message": sprintf(
			"Span '%s' has name templates that derive the same ID `%s`: %s, so add annotations.code_generation.name_templates to give each template an ID.",
			[span_name, collision.id, format_name_template_patterns(collision.patterns)],
		),
		"level": "violation",
		"signal_type": "span",
		"signal_name": span_name,
	}
}

guaranteed_span_name_template_id_collisions(templates) := [collision |
	some sequence in placeholder_sequences(templates)
	patterns := [template_pattern(template) |
		some template in templates
		template_attributes(template) == sequence
	]
	count(patterns) > 1
	collision := {
		"id": derived_span_name_template_id(sequence),
		"patterns": patterns,
	}
]

placeholder_sequences(templates) := {sequence |
	some template in templates
	sequence := template_attributes(template)
}

derived_span_name_template_id(sequence) := "fallback" if {
	count(sequence) == 0
} else := id if {
	short_names := [short |
		some key in sequence
		segments := split(key, ".")
		short := lower(concat("_", array.slice(segments, 1, count(segments))))
	]
	id := concat("", ["by_", concat("_and_", short_names)])
}

deny contains finding if {
	some event in input.registry.events
	count(split(event.name, ".")) < 2

	finding := {
		"id": "go_codegen_event_without_namespace",
		"context": {},
		"message": sprintf(
			"Event '%s' has no namespace. The Go template puts each event in a package named for its namespace and names it after the rest of the name, so the name needs both.",
			[event.name],
		),
		"level": "violation",
		"signal_type": "event",
		"signal_name": event.name,
	}
}

# The value type follows the code_generation.metric_value_type annotation the
# OpenTelemetry semantic conventions use; a missing and a misspelled one fail
# the same way.
deny contains finding if {
	some metric in input.registry.metrics
	value_type := object.get(metric, ["annotations", "code_generation", "metric_value_type"], "")
	not value_type in renderable_value_types

	finding := {
		"id": "go_codegen_invalid_metric_value_type",
		"context": {"metric_value_type": value_type},
		"message": sprintf(
			"Metric '%s' must set annotations.code_generation.metric_value_type to one of: %s. The Go template reads the instrument's value type from it.",
			[metric.name, concat(", ", sort(renderable_value_types))],
		),
		"level": "violation",
		"signal_type": "metric",
		"signal_name": metric.name,
	}
}

# Experimental: annotations.aggregation mirrors the metric aggregation field
# proposed in https://github.com/open-telemetry/weaver/issues/844 until the
# registry schema has one. The Go template accepts only what the Go API can
# express, which is explicit bucket boundaries on a histogram.
deny contains finding if {
	some metric in input.registry.metrics
	aggregation := metric.annotations.aggregation
	problem := aggregation_problem(metric.instrument, aggregation)

	finding := {
		"id": "go_codegen_invalid_aggregation",
		"context": {"aggregation": aggregation},
		"message": sprintf(
			"Metric '%s' sets annotations.aggregation, but %s.",
			[metric.name, problem],
		),
		"level": "violation",
		"signal_type": "metric",
		"signal_name": metric.name,
	}
}

aggregation_problem(instrument, aggregation) := "the Go template supports it only on a histogram" if {
	instrument != "histogram"
} else := "it must be an object with a method and parameters" if {
	not is_object(aggregation)
} else := "the Go template supports only the explicithistogram method" if {
	object.get(aggregation, "method", "") != "explicithistogram"
} else := "the Go API can express only parameters.boundaries" if {
	not only_boundaries(aggregation)
} else := "parameters.boundaries must be a non-empty list of numbers" if {
	not number_list(aggregation.parameters.boundaries)
} else := "parameters.boundaries must be in strictly increasing order" if {
	bounds := aggregation.parameters.boundaries
	some i, bound in bounds
	i > 0
	bound <= bounds[i - 1]
}

only_boundaries(aggregation) if {
	every key, _ in aggregation {
		key in {"method", "parameters"}
	}
	is_object(aggregation.parameters)
	every key, _ in aggregation.parameters {
		key == "boundaries"
	}
}

number_list(bounds) if {
	is_array(bounds)
	count(bounds) > 0
	every bound in bounds {
		is_number(bound)
	}
}

# The OpenTelemetry schema URL ends in the schema version, and weaver resolves
# a registry without a manifest to a placeholder URL that names no schema.
deny contains finding if {
	schema_url := object.get(input, "schema_url", "")
	not versioned_schema_url(schema_url)

	finding := {
		"id": "go_codegen_invalid_schema_url",
		"context": {"schema_url": schema_url},
		"message": sprintf(
			"The registry schema_url '%s' must be declared in the registry manifest and end in the schema version, such as 'https://example.com/schemas/1.0.0'. The Go template ties every instrument to it.",
			[schema_url],
		),
		"level": "violation",
	}
}

versioned_schema_url(schema_url) if {
	schema_url != "https://unknown/unknown"
	regex.match(`^https?://[^/]+(/[^/]+)*/[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$`, schema_url)
}

# A metric refinement records into the instrument of the metric it refines,
# so it cannot change how that instrument is created.
deny contains finding if {
	some refinement in object.get(input, ["refinements", "metrics"], [])
	refinement.id != refinement.name
	some base in input.registry.metrics
	base.name == refinement.name
	some field in ["metric_value_type", "aggregation"]
	object.get(refinement, refinement_field_path[field], null) != object.get(base, refinement_field_path[field], null)

	finding := {
		"id": "go_codegen_refinement_changes_instrument",
		"context": {"refined_metric": base.name, "field": field},
		"message": sprintf(
			"Metric refinement '%s' sets a different %s than '%s'. The Go template records a refinement into the instrument of the metric it refines, so both must create it the same way.",
			[refinement.id, field, base.name],
		),
		"level": "violation",
		"signal_type": "metric",
		"signal_name": refinement.id,
	}
}

refinement_field_path := {
	"metric_value_type": ["annotations", "code_generation", "metric_value_type"],
	"aggregation": ["annotations", "aggregation"],
}
