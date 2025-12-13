#!/bin/zsh
# curl -v -X GET "http://localhost:3040/vehicle"
# curl -v -X PUT "http://localhost:3040/vehicle"

# curl -v -X POST "http://localhost:3040/vehicle" \
# -H "Content-Type: application/json" \
# -d '{"manufacturer":"BMW","model":"GT-360","year":2025}'

curl -v -X POST "http://localhost:3040/vehicle?manufacturer=Tesla&model=Cybertruck&year=2025&first_name=Hriteek&last_name=Roy" 

curl -v -X PUT "http:/localhost:3040/vehicle" \
-H "Content-Type: application/json" \
-d '{"first_name":"Pradip","last_name":"Debnath"}' \