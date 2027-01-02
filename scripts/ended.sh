# Sourced by zsh scripts that wait for what they have started: `ended PID` waits and answers as that job did.
# zsh's own `wait` answers 17, 19 or 145 for a job that was paused and went on meanwhile, as if it had failed and sometimes before it has ended. Asked again, it
# tells the truth. (bash waits through it.) What `$(...)` ran isn't covered: after a pause its status is 19 too.
ended() { local r; while true; do wait $1 && return 0 || r=$?; (( r >= 17 && r <= 19 || r >= 145 && r <= 147 )) || return $r; done; }
