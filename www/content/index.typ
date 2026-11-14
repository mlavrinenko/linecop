#import "../templates/layout.typ": page

#show: page.with(
  title: "linecop",
  summary: "Patrols your code base to enforce line count limits.",
)

linecop checks a code base against line limits and reports the files that exceed them.
