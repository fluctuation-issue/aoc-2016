current_dir=$(realpath $(dirname "$0"))
parent_dir=$(dirname "$current_dir")
sh $parent_dir/aoc-scripts/run_day.sh "$1" "$2" 2016
