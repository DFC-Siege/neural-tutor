use super::catalog::CatalogTool;
use crate::language_models::saved_connection::ConnectionId;

const REUSE_INSTRUCTIONS: &str = "\
name of a tool in tools: Either a built-in kind such as function_plot, or the name of a tool listed \
under 'Custom tools', copied exactly. Besides the built-in tools, add at most two custom tools, only when trying one out makes \
this answer clearer and its language fits the lesson. Its inputs have one value for every input of \
the tool, in the same order. The task tells the learner in one sentence what to \
try and notice. When the learner wants an existing tool to be different, say that the Change button \
below the tool does that.";

const REQUEST_INSTRUCTIONS: &str = "\
new_custom_tools: Usually empty. At most one small interactive tool that a programmer then makes, \
only when seeing or trying something is what makes this answer click, and neither the tools above \
nor the custom tools can show it. When the learner asks for a tool, app or simulation, always \
request it here, and say in the explanation that it is being made and appears below. Never say that \
you cannot make one. purpose describes in a few sentences what the learner sees, what \
they can change and what happens then, for a programmer who does not know the lesson. Keep it \
general, so other lessons can use the tool, and never mention the learner. inputs are the things \
that differ between lessons, at most four, each with a short name, a description of its format, and \
the value for this lesson. The tool has no internet or images, but it \
can make sounds, such as notes and chords, and it can remember what the learner did for a next \
visit. When a tool is used over several days, such as following a pattern or a recipe, say in \
purpose what it has to remember. Write the purpose in the \
language of the lesson, because the tool uses that language. The task tells the learner in one \
sentence what to try and notice.";

const NO_REQUEST_INSTRUCTIONS: &str = "\
new_custom_tools: Always empty. When the learner asks for a tool, app or simulation, say that this \
application can make one once they choose a model under New tools in the settings, and that they \
can then ask again. Then help them as well as you can without it.";

pub fn describe_custom_tool_instructions(builder: Option<ConnectionId>) -> String {
    let request_instructions = match builder {
        Some(_) => REQUEST_INSTRUCTIONS,
        None => NO_REQUEST_INSTRUCTIONS,
    };
    format!("{REUSE_INSTRUCTIONS}\n\n{request_instructions}")
}

pub fn describe_catalog(catalog: &[CatalogTool]) -> String {
    catalog
        .iter()
        .map(|tool| {
            let inputs: Vec<_> = tool
                .inputs
                .iter()
                .map(|input| format!("{} ({})", input.name, input.description))
                .collect();
            format!(
                "{}: {} Inputs: {}\n",
                tool.name,
                tool.description,
                inputs.join(", ")
            )
        })
        .collect()
}
