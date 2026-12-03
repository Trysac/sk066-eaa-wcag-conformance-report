# Lite scanner for eight WCAG 2.2 AA heuristics. Prints file:line: RULE message.
# Heuristic and line based: a tag split over several lines is not analysed.
function report(rule, text) {
    print FILENAME ":" FNR ": " rule " " text
    found = 1
}
FNR == 1 { prev = 0 }
{
    line = tolower($0)
    if (line ~ /<img([[:space:]]|\/|>)/ && line !~ /<img[^>]*[[:space:]]alt([[:space:]]*=|[[:space:]]|\/|>)/) {
        report("SK066-R01", "image has no alt attribute")
    }
    rest = line
    while (match(rest, /<label[^>]*[[:space:]]for=["']?[^"' >]+/)) {
        chunk = substr(rest, RSTART, RLENGTH)
        sub(/.*for=["']?/, "", chunk)
        labelfor[FILENAME SUBSEP chunk] = 1
        rest = substr(rest, RSTART + RLENGTH)
    }
    if (line ~ /<(input|select|textarea)([[:space:]]|\/|>)/ && line !~ /type=["']?(hidden|submit|button|reset|image)/ && line !~ /aria-label(ledby)?=/ && line !~ /<label/) {
        if (match(line, /[[:space:]]id=["']?[^"' >]+/)) {
            chunk = substr(line, RSTART, RLENGTH)
            sub(/.*id=["']?/, "", chunk)
            npend++
            pfile[npend] = FILENAME
            pline[npend] = FNR
            pid[npend] = chunk
        } else {
            report("SK066-R02", "form control has no accessible label")
        }
    }
    if (line ~ /<html([[:space:]]|>|$)/ && line !~ /lang=/) {
        report("SK066-R03", "html element has no lang attribute")
    }
    rest = line
    while (match(rest, /<h[1-6]([[:space:]]|>)/)) {
        level = substr(rest, RSTART + 2, 1) + 0
        if (prev > 0 && level > prev + 1) {
            report("SK066-R04", "heading level skipped")
        }
        prev = level
        rest = substr(rest, RSTART + RLENGTH)
    }
    if (line ~ /<a[[:space:]][^>]*href[^>]*>[[:space:]]*<\/a>/ || line ~ /<button[^>]*>[[:space:]]*<\/button>/ || line ~ /<(a[[:space:]][^>]*href|button)[^>]*>[[:space:]]*(click here|here|read more|more|link|learn more)[[:space:]]*\.?<\/(a|button)>/) {
        report("SK066-R05", "link or button has no name or vague text")
    }
    if (line ~ /name=["']?viewport/ && (line ~ /user-scalable=(no|0)/ || line ~ /maximum-scale=(0|1)(\.[0-9]+)?([^0-9.]|$)/)) {
        report("SK066-R06", "viewport blocks or limits zoom")
    }
    if (line ~ /tabindex=["']?[1-9]/) {
        report("SK066-R07", "positive tabindex changes focus order")
    }
    if (line ~ /aria-hidden=["']?true/ && (line ~ /<(a[[:space:]][^>]*href|button|input|select|textarea)/ || line ~ /tabindex=["']?0/)) {
        report("SK066-R08", "aria-hidden on a focusable element")
    }
}
END {
    for (n = 1; n <= npend; n++) {
        if (!((pfile[n] SUBSEP pid[n]) in labelfor)) {
            print pfile[n] ":" pline[n] ": SK066-R02 form control has no accessible label"
            found = 1
        }
    }
    if (found) exit 1
    exit 0
}
